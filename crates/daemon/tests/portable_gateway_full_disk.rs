//! The portable gateway's reads against a fixture daemon whose state root cannot be written: a full disk
//! (`ENOSPC` on every write, truncate and allocate), a failed write (`EIO` on every write) and a held failed sync,
//! and the same daemon once the fault is lifted. Bind, Find and Read change no record, so each test holds their
//! answers during the fault to the answers before it, and holds the daemon to serving reads and seeding commits
//! again after it, with no restart.
//!
//! From the outside seat h27 (attack, hardening), on d92f1a905 of eid/eid-1/1370-kernel-read-ends-with-request.
//! The fault is made in the fixture process alone by `support/storage_fault.c`, the library of the outside seat h08
//! (cadede554), taken as it stands: it is built here with the C compiler and preloaded into the fixture, and it
//! refuses calls on regular files under the fixture's state root while a flag file holds a word. Its head states
//! its limits: a write through a memory map and a raw system call pass, and a new file can still be made.
//!
//! Each test prints what the gateway answered before, during and after the fault, and the calls the library
//! refused. Run one with
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_full_disk -- --nocapture --test-threads 1
//! ```

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use host_runtime::TargetKind;
use portable_contract::{BindAnswer, BindBody, BindRequest, FindRequest, ReadRequest, Refusal};
use portable_gateway::{
    Gateway, GatewayConfig, Received, SeedError, SeedMemory, SeedStatement, Written, seed,
};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch, wait_for_store};

/// The storage-fault library's source; its head states its words and its limits.
const STORAGE_FAULT_SOURCE: &str = include_str!("support/storage_fault.c");

/// Builds the storage-fault library in `directory` and answers its path.
fn storage_fault_library(directory: &Path) -> PathBuf {
    let source = directory.join("storage_fault.c");
    let library = directory.join("libstorage_fault.so");
    std::fs::write(&source, STORAGE_FAULT_SOURCE).expect("the library's source is written");
    let output = Command::new("cc")
        .args(["-shared", "-fPIC", "-O1", "-o"])
        .arg(&library)
        .arg(&source)
        .arg("-ldl")
        .output()
        .expect("the C compiler runs");
    assert!(
        output.status.success(),
        "the storage-fault library did not build:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    library
}

/// A fixture daemon on a state root of its own, with the storage-fault library preloaded.
struct Daemon {
    fixture: FixtureProcess,
    scratch: tempfile::TempDir,
}

impl Daemon {
    /// Starts a daemon on the state root under `scratch` and waits until its stores are open, through a client of
    /// the test's own that is closed again, so the daemon's connections are all free for gateways. The fault holds
    /// on the state root, or with `temporary` on a directory of its own that the daemon is given as the directory
    /// of its temporary files (`SQLITE_TMPDIR`) and on nothing else.
    async fn start_in(scratch: tempfile::TempDir, temporary: bool, ready: bool) -> Self {
        let root = scratch.path().join("state");
        let faulted = if temporary {
            scratch.path().join("temporary")
        } else {
            root.clone()
        };
        let _ = std::fs::create_dir(&faulted);
        let _ = std::fs::create_dir(&root);
        let _ = std::fs::create_dir(scratch.path().join("home"));
        let _ = std::fs::create_dir(scratch.path().join("config-home"));
        let library = scratch.path().join("libstorage_fault.so");
        let library = if library.is_file() {
            library
        } else {
            storage_fault_library(scratch.path())
        };
        let path = |name: &str| scratch.path().join(name).to_str().unwrap().to_owned();
        let mut launch = Launch::at(root.clone())
            .config_home(&scratch.path().join("config-home"))
            .env("LD_PRELOAD", library.to_str().unwrap())
            .env("EIDNARA_TEST_FAULT_FLAG", &path("fault"))
            .env("EIDNARA_TEST_FAULT_LOG", &path("fault.log"))
            .env("EIDNARA_TEST_FAULT_ROOT", faulted.to_str().unwrap());
        if temporary {
            launch = launch.env("SQLITE_TMPDIR", faulted.to_str().unwrap());
        }
        let fixture = launch.start();
        if ready {
            let client = fixture.client().await;
            let route = fixture
                .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
                .await;
            wait_for_store(&client, route, "readiness").await;
            client.close().await.expect("the readiness client closes");
        }
        // The daemon releases a closed connection a moment after the close returns.
        tokio::time::sleep(Duration::from_secs(1)).await;
        Self { fixture, scratch }
    }

    async fn start() -> Self {
        Self::start_in(tempfile::tempdir().expect("scratch directory"), false, true).await
    }

    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.fixture.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// Sets the fault to `word`, one of the library's words, or lifts it.
    fn fault(&self, word: Option<&str>) {
        let flag = self.scratch.path().join("fault");
        match word {
            Some(word) => std::fs::write(&flag, word).expect("the flag is written"),
            None => std::fs::remove_file(&flag).expect("the flag is removed"),
        }
    }

    /// The calls the library refused so far, each as its call and its file's directory and name, with how often it
    /// came. A file unlinked while open reads with ` (deleted)` behind its name.
    fn refused(&self) -> BTreeMap<String, usize> {
        let log =
            std::fs::read_to_string(self.scratch.path().join("fault.log")).unwrap_or_default();
        let mut calls = BTreeMap::new();
        for line in log.lines() {
            let (call, path) = line.split_once(' ').unwrap_or((line, ""));
            let path = Path::new(path);
            let parent = path.parent().and_then(Path::file_name).unwrap_or_default();
            let name = path.file_name().unwrap_or_default();
            let file = format!("{}/{}", parent.to_string_lossy(), name.to_string_lossy());
            *calls.entry(format!("{call} {file}")).or_default() += 1;
        }
        calls
    }

    /// Ends the daemon, by its own shutdown or with SIGKILL, and answers its scratch directory, which holds the
    /// state root.
    fn ended(self, killed: bool) -> tempfile::TempDir {
        let Self {
            mut fixture,
            scratch,
        } = self;
        if killed {
            fixture.kill();
        } else {
            fixture.shutdown();
        }
        scratch
    }

    /// Whether the fixture process still runs.
    fn runs(&self) -> bool {
        Path::new(&format!("/proc/{}", self.fixture.pid())).exists()
    }
}

fn bind_request(workspace: &str) -> BindRequest {
    BindRequest {
        request_id: "b-1".to_owned(),
        versions: vec![1],
        workspace: workspace.to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-1".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

/// The handle of a bound answer, or the refusal.
fn bound(answer: &BindAnswer) -> Result<String, Refusal> {
    match &answer.body {
        BindBody::Bound { handle, .. } => Ok(handle.clone()),
        BindBody::Refused { refusal, .. } => Err(*refusal),
    }
}

/// A gateway and the handle of its Bind of `workspace`, or Bind's refusal, within ten seconds.
async fn bind(daemon: &Daemon, workspace: &str) -> Result<(Gateway, String), String> {
    let mut gateway = Gateway::new(daemon.config());
    let request = bind_request(workspace);
    let answer = tokio::time::timeout(Duration::from_secs(10), gateway.bind(&request));
    match answer.await {
        Ok(answer) => match bound(&answer) {
            Ok(handle) => Ok((gateway, handle)),
            Err(refusal) => Err(format!("{refusal:?}")),
        },
        Err(_) => Err("no answer in 10 s".to_owned()),
    }
}

/// One call's answer as JSON without its request id, or what took its place when none came in ten seconds.
async fn within<T: serde::Serialize>(call: impl Future<Output = T>) -> Value {
    match tokio::time::timeout(Duration::from_secs(10), call).await {
        Ok(answer) => {
            let mut answer = serde_json::to_value(answer).expect("an answer encodes");
            if let Some(members) = answer.as_object_mut() {
                members.remove("request_id");
            }
            answer
        }
        Err(_) => json!("no answer in 10 s"),
    }
}

/// The gateway's Find of `alpha` in its workspace, with a deadline of five seconds.
async fn find(gateway: &Gateway, handle: &str) -> Value {
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: "alpha".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 5000,
        candidates: None,
    };
    within(gateway.find(&request, Received::now())).await
}

/// The gateway's Read of `memory` at the revision it was written at, with a deadline of five seconds.
async fn read(gateway: &Gateway, handle: &str, memory: &Written) -> Value {
    let request = ReadRequest {
        request_id: "r-1".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: memory.object_id.clone(),
        revision: memory.revision,
        deadline_ms: 5000,
    };
    within(gateway.read(&request, Instant::now())).await
}

/// What a binding answers of its workspace's memory: its Find of `alpha` and a Read of each of `memories`.
async fn answers(gateway: &Gateway, handle: &str, memories: &[Written]) -> Value {
    let mut reads = Vec::new();
    for memory in memories {
        reads.push(read(gateway, handle, memory).await);
    }
    json!({"find": find(gateway, handle).await, "reads": reads})
}

/// [`answers`] through a new gateway's Bind of `workspace`, or the Bind's refusal.
async fn answers_of_a_new_binding(daemon: &Daemon, workspace: &str, memories: &[Written]) -> Value {
    match bind(daemon, workspace).await {
        Ok((gateway, handle)) => {
            let answers = answers(&gateway, &handle, memories).await;
            gateway.close().await;
            answers
        }
        Err(refusal) => json!({"bind": refusal}),
    }
}

/// Seeds the memory `name` with `text` in the workspace `ws-alpha`, within a minute.
async fn put(daemon: &Daemon, name: &str, text: &str) -> Result<Written, String> {
    let statement = SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    };
    let config = daemon.config();
    let request = bind_request("ws-alpha");
    let seeded = tokio::time::timeout(Duration::from_secs(60), seed(&config, &request, &statement));
    match seeded.await {
        Ok(Ok(written)) => Ok(written),
        Ok(Err(SeedError::Refused(refusal))) => Err(format!("refused: {refusal:?}")),
        Ok(Err(SeedError::Rejected(words))) => Err(format!("rejected: {words}")),
        Ok(Err(SeedError::Unknown(code))) => Err(format!("unknown: {code}")),
        Err(_) => Err("no answer in 60 s".to_owned()),
    }
}

/// The keys of a Find's results, in the answer's order.
fn keys(answers: &Value) -> Vec<&str> {
    let results = answers["find"]["results"].as_array();
    (results.into_iter().flatten())
        .filter_map(|result| result["key"].as_str())
        .collect()
}

/// A daemon that serves a bound gateway meets the fault `word` under its state root, and the fault is lifted.
///
/// Before the fault three memories are seeded and a gateway is bound. During it the test asks that binding, a new
/// binding of the same workspace and a binding of a workspace the daemon has not seen, sends one seeding commit,
/// waits three seconds for the daemon's own periodic work, and asks the first binding again. After it the test
/// asks the first binding, sends the refused statement again and one more, and asks a new binding.
///
/// Bind, Find and Read change no record, so every answer of the three memories during and after the fault must
/// equal the answer before it; the statement sent during the fault must be written once the fault is lifted; and
/// the fixture must still run.
async fn reads_hold_through(word: &str) {
    let daemon = Daemon::start().await;
    let mut kept = Vec::new();
    for name in ["one", "two", "three"] {
        let text = format!("alpha {name}");
        kept.push(put(&daemon, name, &text).await.expect("seeded"));
    }
    let (first, handle) = bind(&daemon, "ws-alpha")
        .await
        .expect("bound before the fault");
    let before = answers(&first, &handle, &kept).await;
    println!("[{word}] before: {before}");
    assert_eq!(keys(&before).len(), 3, "the Find before the fault");
    assert_eq!(before["find"]["sources"][0]["outcome"], "complete");

    daemon.fault(Some(word));
    let during = answers(&first, &handle, &kept).await;
    println!("[{word}] during, the first binding: {during}");
    let second = answers_of_a_new_binding(&daemon, "ws-alpha", &kept).await;
    println!("[{word}] during, a new binding of the workspace: {second}");
    let fresh = answers_of_a_new_binding(&daemon, "ws-gamma", &[]).await;
    println!("[{word}] during, a binding of a new workspace: {fresh}");
    let refused = put(&daemon, "four", "alpha four").await;
    println!("[{word}] during, a seeding commit: {refused:?}");
    tokio::time::sleep(Duration::from_secs(3)).await;
    let later = answers(&first, &handle, &kept).await;
    println!("[{word}] during, the first binding three seconds on: {later}");
    let unseen = answers_of_a_new_binding(&daemon, "ws-alpha", &kept).await;
    println!("[{word}] during, a new binding behind the refused commit: {unseen}");

    daemon.fault(None);
    let after = answers(&first, &handle, &kept).await;
    println!("[{word}] after, the first binding: {after}");
    let again = put(&daemon, "four", "alpha four").await;
    println!("[{word}] after, the refused statement again: {again:?}");
    let fifth = put(&daemon, "five", "alpha five").await;
    println!("[{word}] after, one more statement: {fifth:?}");
    let all = answers_of_a_new_binding(&daemon, "ws-alpha", &kept).await;
    println!("[{word}] after, a new binding: {all}");
    println!("[{word}] the fixture runs: {}", daemon.runs());
    println!("[{word}] refused calls: {:#?}", daemon.refused());
    first.close().await;

    let mut faults = Vec::new();
    let mut hold = |name: &str, answer: &Value| {
        if answer != &before {
            faults.push(format!("{name} answered {answer}"));
        }
    };
    hold("during the fault, the first binding", &during);
    hold("during the fault, a new binding of the workspace", &second);
    hold(
        "during the fault, the first binding three seconds on",
        &later,
    );
    hold(
        "during the fault, a new binding behind the refused commit",
        &unseen,
    );
    hold("after the fault, the first binding", &after);
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    if fresh != json!({"find": {"results": [], "sources": [complete]}, "reads": []}) {
        faults.push(format!(
            "during the fault, a binding of a new workspace answered {fresh}"
        ));
    }
    if refused.is_ok() {
        faults.push("a seeding commit was written during the fault".to_owned());
    }
    if again.is_err() || fifth.is_err() {
        faults.push(format!(
            "after the fault the seeding commits answered {again:?} and {fifth:?}"
        ));
    }
    if keys(&all).len() != 5 || all["find"]["sources"][0] != complete {
        faults.push(format!(
            "after the fault and two commits a new binding answered {all}"
        ));
    }
    if !daemon.runs() {
        faults.push("the fixture ended".to_owned());
    }
    assert!(faults.is_empty(), "[{word}] {faults:#?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reads_hold_while_every_write_under_the_state_root_fails_with_enospc() {
    reads_hold_through("enospc-all").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reads_hold_while_a_growing_write_under_the_state_root_fails_with_enospc() {
    reads_hold_through("enospc").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reads_hold_while_every_write_under_the_state_root_fails_with_eio() {
    reads_hold_through("eio").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reads_hold_while_every_sync_under_the_state_root_fails() {
    reads_hold_through("fsync").await;
}

/// The unmapped workspace `ws-alpha` as the daemon knows it: the root a gateway's Bind of it opens its route at.
fn alpha_root() -> PathBuf {
    portable_gateway::unmapped_root("ws-alpha")
}

/// Commits `count` memories from `first` on, each in a commit of its own, through a route as a plugin opens one
/// at the workspace's root. Their text holds no term of the tests' Find.
async fn commit_memories(daemon: &Daemon, first: usize, count: usize) {
    use daemon::kernel_route_fixtures::{commit_request, route_identity, sha256_hex};
    let root = alpha_root();
    let client = daemon.fixture.client().await;
    let target = host_runtime::RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = client
        .open_route(target, route_identity(&root, "opencode", "bulk"))
        .await
        .expect("route opens");
    for index in first..first + count {
        let id = format!("bulk-{index:07}");
        let operations = vec![json!({"op": "insert_decision", "spec": {
            "decision_id": format!("dec-{id}"),
            "object_id": id,
            "domain_id": "memory",
            "decision_kind": "DECISION",
            "payload": {"summary": format!("bulk {index}"), "rationale": ""},
            "source_id": "eidnara_memory",
            "source_revision": 1,
        }})];
        let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
        let mut request = commit_request(&root, "bulk", &id, operations, vec![]);
        request["intent"]["actor"] = json!("agent:opencode");
        request["intent"]["request_digest"] = json!(digest);
        let answer = support::direct_host::request_json(&client, route, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    client.close().await.expect("the client closes");
    tokio::time::sleep(Duration::from_millis(200)).await;
}

/// A daemon whose data root is healthy and whose directory of temporary files is full: every write to a file
/// there fails with `ENOSPC`. The workspace grows by commits of one memory each, in steps; at each step the test
/// asks a Find without the fault and with it. A Find changes no record, so each must answer the three memories
/// seeded first, `complete`. `H27_COMMITS` and `H27_STEP` set the commits in all and in each step.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_find_holds_while_the_daemons_temporary_directory_is_full() {
    let number = |name: &str, default: usize| {
        std::env::var(name)
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(default)
    };
    let (total, step) = (number("H27_COMMITS", 20_000), number("H27_STEP", 10_000));
    let daemon =
        Daemon::start_in(tempfile::tempdir().expect("scratch directory"), true, true).await;
    let mut kept = Vec::new();
    for name in ["one", "two", "three"] {
        kept.push(
            put(&daemon, name, &format!("alpha {name}"))
                .await
                .expect("seeded"),
        );
    }
    let (gateway, handle) = bind(&daemon, "ws-alpha").await.expect("bound");
    let mut faults = Vec::new();
    let mut committed = 0;
    loop {
        let started = Instant::now();
        let healthy = find(&gateway, &handle).await;
        let took = started.elapsed();
        daemon.fault(Some("enospc-all"));
        let full = find(&gateway, &handle).await;
        daemon.fault(None);
        let word = |answer: &Value| {
            answer["sources"][0]["outcome"]
                .as_str()
                .unwrap_or("?")
                .to_owned()
        };
        let count = |answer: &Value| answer["results"].as_array().map_or(0, Vec::len);
        println!(
            "{committed} commits: healthy {} with {} results in {took:?}; temporary directory full: {} with {} \
             results; refused calls so far: {:?}",
            word(&healthy),
            count(&healthy),
            word(&full),
            count(&full),
            daemon.refused()
        );
        // The fault held through the second Find alone, so a refused call is a write that Find made the daemon make.
        let refused = daemon.refused();
        if !refused.is_empty() || (word(&healthy) == "complete" && full != healthy) {
            faults.push(format!(
                "at {committed} commits a Find answered {full} where it answered {healthy} before the fault, \
                 and the daemon's refused writes are {refused:?}"
            ));
        }
        if committed >= total || !faults.is_empty() {
            break;
        }
        let started = Instant::now();
        commit_memories(&daemon, committed, step).await;
        committed += step;
        println!("committed {step} more in {:?}", started.elapsed());
    }
    gateway.close().await;
    assert!(faults.is_empty(), "{faults:#?}");
}

/// A daemon started while its state root is full, over a store that holds three memories and that the daemon
/// before it closed by its own shutdown, or left behind a SIGKILL. The test asks a new binding for the memories
/// while the fault holds, again once it is lifted, and again behind a further shutdown and start, and prints the
/// calls the library refused, which are the writes the start made.
async fn a_start_on_a_full_root(
    word: &str,
    killed: bool,
) -> (Value, Value, Value, Value, BTreeMap<String, usize>) {
    let daemon = Daemon::start().await;
    let mut kept = Vec::new();
    for name in ["one", "two", "three"] {
        kept.push(
            put(&daemon, name, &format!("alpha {name}"))
                .await
                .expect("seeded"),
        );
    }
    let before = answers_of_a_new_binding(&daemon, "ws-alpha", &kept).await;
    let scratch = daemon.ended(killed);
    std::fs::write(scratch.path().join("fault"), word).expect("the flag is written");
    let _ = std::fs::remove_file(scratch.path().join("fault.log"));
    let daemon = Daemon::start_in(scratch, false, false).await;
    tokio::time::sleep(Duration::from_secs(5)).await;
    let during = answers_of_a_new_binding(&daemon, "ws-alpha", &kept).await;
    let refused = daemon.refused();
    daemon.fault(None);
    tokio::time::sleep(Duration::from_secs(5)).await;
    let lifted = answers_of_a_new_binding(&daemon, "ws-alpha", &kept).await;
    let daemon = Daemon::start_in(daemon.ended(true), false, true).await;
    let restarted = answers_of_a_new_binding(&daemon, "ws-alpha", &kept).await;
    let brief = |answers: &Value| {
        let reads: Vec<&str> = (answers["reads"].as_array().into_iter().flatten())
            .map(|read| read["outcome"].as_str().unwrap_or("?"))
            .collect();
        format!(
            "bind {}, find {} with {} results, reads {reads:?}",
            answers["bind"],
            answers["find"]["sources"][0]["outcome"],
            keys(answers).len()
        )
    };
    println!("[{word}, killed: {killed}] before: {}", brief(&before));
    println!(
        "[{word}, killed: {killed}] started on the full root: {}",
        brief(&during)
    );
    println!(
        "[{word}, killed: {killed}] the same daemon, the fault lifted: {}",
        brief(&lifted)
    );
    println!(
        "[{word}, killed: {killed}] behind a further start: {}",
        brief(&restarted)
    );
    println!(
        "[{word}, killed: {killed}] writes the start on the full root was refused: {refused:#?}"
    );
    (before, during, lifted, restarted, refused)
}

/// The contract's stated limit, with its cause on a full root: a daemon whose store did not open when it started
/// binds, and answers every Find and Read that reads the store `unavailable` until it is started again, also
/// once the fault is lifted. What this adds is which write the start was refused. Under each fault, behind a
/// clean close and behind a kill, every refused call names a file of the memory store (`store.db` with its log
/// and its log's index, there and in the copy the start inspects, and the store's lease), which no Find or Read
/// reads; the kernel store, which they do read, is not reached.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_daemon_started_on_a_full_root_serves_no_read_until_it_is_started_again() {
    for word in ["enospc", "enospc-all", "eio"] {
        for killed in [false, true] {
            let (before, during, lifted, restarted, refused) =
                a_start_on_a_full_root(word, killed).await;
            let unserved = |answers: &Value| {
                answers["bind"] == Value::Null
                    && answers["find"]["sources"][0]["outcome"] == "unavailable"
                    && (answers["reads"].as_array().into_iter().flatten())
                        .all(|read| read["outcome"] == "unavailable")
            };
            assert!(unserved(&during), "[{word}, killed: {killed}] {during}");
            assert!(unserved(&lifted), "[{word}, killed: {killed}] {lifted}");
            assert_eq!(restarted, before, "[{word}, killed: {killed}]");
            let of_the_memory_store = |call: &String| {
                // The memory store is `store.db` with its log and its log's index, in `context` and in the copy the
                // start inspects, and its lease stands in `context`; the kernel store is `kernel.sqlite` in
                // `context/kernel`, with its lease in `leases`.
                let file = call.split(' ').nth(1).unwrap_or_default();
                let (directory, name) = file.split_once('/').unwrap_or_default();
                name.starts_with("store.db") || (directory == "context" && name.ends_with(".lease"))
            };
            assert!(
                !refused.is_empty() && refused.keys().all(of_the_memory_store),
                "[{word}, killed: {killed}] {refused:?}"
            );
        }
    }
}
