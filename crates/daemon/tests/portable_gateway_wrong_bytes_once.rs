//! Find behind one moment of wrong bytes from the store's device, through `eidnara-host gateway` and the fixture
//! daemon.
//!
//! The contract answers `unavailable` for a source that could not be searched and tells the caller to send the
//! request again. That holds while the store is at fault. Here the fault ends: the kernel's log holds zeros in
//! place of its pages for the length of one Find, as a device that answers wrong bytes once would give them, and
//! is then whole again, byte for byte. The Find inside that moment answers `unavailable`, which is right. Every
//! Find after it answers `unavailable` as well, on every gateway and for every workspace of the daemon, while
//! each Read answers `content`: the daemon's scan keeps what it read in that moment, and nothing reads the log
//! again until a commit changes the store or the daemon starts anew. A workspace that nobody writes to, which is
//! all the contract's version 1 asks of a host, then has no Find until an operator restarts the daemon. A read
//! that fails with an error, in place of wrong bytes, does not stay: the next Find is `complete`.
//!
//! The writer keeps what it read as the readers do. A commit that meets the zeros is refused, and so is every
//! commit after it over the whole log, while Find and Read serve; no commit succeeds, so none changes the store,
//! and only a restart of the daemon ends it.
//!
//! The first test fails on the Finds that answer `unavailable` over a whole log, the second on the commits that
//! are refused over one. Found by the outside seat `outside-attack-faults` (h21) of the portable memory interface
//! campaign; its probes and figures stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::io::{BufRead as _, BufReader, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest the test waits for one answer, for the store to open and for the log to rest.
const WAIT: Duration = Duration::from_secs(60);

/// The records of the workspace, each with a text of 3,000 bytes, so that their pages pass what one Read by key
/// brings into the daemon's memory.
const RECORDS: usize = 24;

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
        let answer = self.exchange(
            &json!({"find": {"request_id": "f", "handle": handle, "query": "tigers",
            "sources": ["memory"], "limit": 32, "deadline_ms": 5000}}),
        );
        let outcome = answer["sources"][0]["outcome"]
            .as_str()
            .unwrap_or_else(|| panic!("a Find's answer holds a report: {answer}"));
        let results = answer["results"].as_array().map_or(0, Vec::len);
        (outcome.to_owned(), results)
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

/// Sends one statement that puts `summary` under `name` through the seeding mode: the memory's object id and
/// revision, or `None` where the daemon refused the statement.
fn written_once(data_root: &Path, name: &str, summary: &str) -> Option<(String, u64)> {
    let statement = json!({"workspace": WORKSPACE, "write": {"put": {"name": name, "memory": {
        "category": "FACT", "summary": summary, "rationale": "", "source_kind": "assistant",
        "lineage": "eidnara_memory"}}}})
    .to_string();
    let output = Command::new(BIN)
        .args(["gateway", "--seed", &statement])
        .env_clear()
        .env("XDG_DATA_HOME", data_root)
        .stdin(Stdio::null())
        .output()
        .expect("eidnara-host gateway --seed runs");
    output.status.success().then(|| {
        let written: Value =
            serde_json::from_slice(&output.stdout).expect("the seeding mode prints JSON");
        let id = written["object_id"].as_str().expect("an object id");
        let revision = written["revision"].as_u64().expect("a revision");
        (id.to_owned(), revision)
    })
}

/// Writes one memory through the seeding mode and returns its object id and revision. A statement sent while the
/// daemon's store still opens is refused, and is sent again.
fn seeded(data_root: &Path, name: &str, summary: &str) -> (String, u64) {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(written) = written_once(data_root, name, summary) {
            return written;
        }
        assert!(Instant::now() < deadline, "a memory was never written");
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
        let whole = resting(&self.log);
        assert!(
            whole.len() > LOG_HEADER_BYTES,
            "the log holds the records' pages"
        );
        overwrite(
            &self.log,
            LOG_HEADER_BYTES,
            &vec![0; whole.len() - LOG_HEADER_BYTES],
        );
        whole
    }

    /// Writes `whole` back over the log, which must have kept its length, and reads it back.
    fn whole_again(&self, whole: &[u8]) {
        assert_eq!(
            std::fs::read(&self.log).expect("the kernel's log").len(),
            whole.len(),
            "the daemon wrote to its log during the fault, so the test shows nothing"
        );
        overwrite(&self.log, 0, whole);
        assert!(
            std::fs::read(&self.log).expect("the kernel's log") == whole,
            "the log is whole again"
        );
    }
}

/// The Find while the log holds zeros answers `unavailable`. Once the log is whole again, each Find answers
/// `complete` with every record, as each Read answers `content`. A daemon whose scan keeps the zeros it read
/// answers every later Find `unavailable`.
#[test]
fn find_serves_again_once_the_log_is_whole_behind_one_moment_of_wrong_bytes() {
    let mut cold = Cold::start();
    let whole = cold.zeros();
    let (inside, _) = cold.gateway.find(&cold.handle);
    assert_eq!(
        inside, "unavailable",
        "the Find over a log of zeros read none of them, so the test shows nothing"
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
}

/// The commit while the log holds zeros is refused. Once the log is whole again, each commit is written. A daemon
/// whose writer keeps the zeros it read refuses every later commit, while Find and Read serve.
#[test]
fn a_commit_is_written_again_once_the_log_is_whole_behind_one_moment_of_wrong_bytes() {
    let mut cold = Cold::start();
    let whole = cold.zeros();
    let inside = written_once(
        cold.state.path(),
        "inside",
        "tigers written inside the fault",
    );
    assert_eq!(
        inside, None,
        "the commit over a log of zeros read none of them, so the test shows nothing"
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
}
