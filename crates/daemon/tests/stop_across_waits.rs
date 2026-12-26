//! Stops of the daemon's process across the timed waits that stand around one memory-capture
//! batch: the batch lease of 180 seconds (`memory_capture/native.rs`, `LEASE_DURATION`), the
//! allowance of 10 seconds that one submission's plans share and the 5 seconds one publication
//! waits (`memory_capture.rs`, `PLAN_COMMIT_BUDGET` and `COMMIT_WAIT`), and the 30 seconds the
//! plugins give one exchange. Each test starts the direct-host fixture's daemon process on a data
//! root of its own, on the real clock, stands in the harness's place (it takes the work that
//! `memory.capture.next` issues and answers it as a model would), stops the process with
//! `kill -STOP`, continues it with `kill -CONT`, and prints what the caller was told, the capture
//! queue's rows and how many stored memories hold each statement.
//!
//! Written by the outside seat h142 (`outside-attack-faults`) at `472741789`. `work_kind`,
//! `store_rows` and `start_with_user_tier` are those of the seat h135's `model_wait_faults.rs`
//! (branch `eid-outside/eid-1/outside-h135-faults`), taken as they stand there.
#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, TargetKind};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, wait_for_store};

/// A count from the environment, for a run that asks for another size.
fn env_count(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// Starts the fixture's daemon with `user_tier` as the user's configuration file.
fn start_with_user_tier(root: &Path, user_tier: &str) -> FixtureProcess {
    let config_home = root.join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).expect("user tier directory");
    std::fs::write(config_home.join("eidnara").join("eidnara.jsonc"), user_tier)
        .expect("user tier");
    support::direct_host::Launch::at(root.to_path_buf())
        .config_home(&config_home)
        .start()
}

/// The user tier under which capture has a model to name.
const USER_TIER: &str = r#"{ "history_summarizer": { "model": "test/model" } }"#;

/// Sends `signal` to the fixture's process, which this test started.
fn signal(fixture: &FixtureProcess, signal: &str) {
    let status = std::process::Command::new("kill")
        .args([signal, &fixture.pid().to_string()])
        .status()
        .expect("kill runs");
    assert!(status.success(), "kill {signal} failed");
}

/// The rows of `sql` over the fixture's memory store, as the `sqlite3` program prints them.
fn store_rows(root: &Path, sql: &str) -> Vec<String> {
    let descriptor = daemon::managed_store_descriptor(root).expect("descriptor");
    let storage::StorageBackend::Sqlite { path } = &descriptor.backend else {
        panic!("the fixture store is SQLite");
    };
    let path: std::path::PathBuf = path.clone().into();
    let output = std::process::Command::new("sqlite3")
        .arg("-readonly")
        .arg(&path)
        .arg(sql)
        .output()
        .expect("sqlite3 runs");
    assert!(
        output.status.success(),
        "sqlite3: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The capture queue in short: for each state of a row, how many rows are in it.
fn queue(root: &Path) -> Vec<String> {
    store_rows(
        root,
        "SELECT state || ' x' || COUNT(*) FROM (SELECT 'attempts=' || attempts || ' failures=' || failures || ' error=' || COALESCE(last_error,'none') \
         || ' frozen=' || (prepared_json IS NOT NULL) || ' committed=' || (commit_seq IS NOT NULL) \
         || ' abandoned=' || (abandoned_at_ms IS NOT NULL) AS state \
         FROM memory_capture_jobs) GROUP BY state ORDER BY state",
    )
}

/// What kind of work a `memory.capture.next` answer hands out, by its instructions.
fn work_kind(work: &Value) -> &'static str {
    let system = work["system"].as_str().unwrap_or_default();
    if work["state"] != "work" {
        "none"
    } else if system == daemon::memory_capture::STATEMENT_READING_SYSTEM_PROMPT {
        "reading"
    } else if system == daemon::memory_capture::STATEMENT_CHANGE_SYSTEM_PROMPT {
        "changes"
    } else {
        "extraction"
    }
}

/// One request as a plugin sends it: `wait` for its answer, and the host's code where it fails.
async fn ask(
    client: &Client,
    route: ClientRoute,
    body: Value,
    wait: Duration,
) -> Result<Value, String> {
    let options = RequestOptions {
        timeout: wait,
        ..RequestOptions::default()
    };
    let body = serde_json::to_vec(&body).expect("request serializes");
    match client.request(route, body, options).await {
        Ok(response) => Ok(serde_json::from_slice(&response.body).expect("response JSON")),
        Err(error) => Err(error.code().to_owned()),
    }
}

/// The 30 seconds a plugin gives `memory.capture.next` and `memory.capture.submit`
/// (`flushMemoryCapture` in `packages/opencode-plugin/src/shared/memory-capture.ts`).
const EXCHANGE: Duration = Duration::from_secs(30);

/// The word that only statement `index` holds.
fn token(index: u64) -> String {
    format!("qz{index:03}x")
}

/// Statement `index` as a user types it.
fn statement(index: u64) -> String {
    format!(
        "The service {} listens on port {} in staging.",
        token(index),
        4_000 + index
    )
}

/// A whole extraction answer for every message of `work`'s prompt, each memory quoting its message.
fn whole_answer(work: &Value) -> Value {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().expect("a prompt"))
        .expect("the extraction prompt is JSON");
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .expect("the prompt lists messages")
        .iter()
        .map(|message| {
            json!({"message_id": message["id"], "memories": [{
                "category": "PROJECT_RULES",
                "content": message["text"],
                "quote": message["text"],
                "speaker": "user",
            }]})
        })
        .collect();
    json!(json!({"version": 1, "decisions": decisions}).to_string())
}

/// The harness's side of one fixture: its connection, its route and its session.
struct Harness {
    fixture: FixtureProcess,
    client: std::sync::Arc<Client>,
    route: ClientRoute,
    session: String,
}

impl Harness {
    async fn start(root: &Path, session: &str) -> Self {
        Self::start_under(root, session, USER_TIER).await
    }

    /// [`Self::start`], with `user_tier` as the user's configuration file.
    async fn start_under(root: &Path, session: &str, user_tier: &str) -> Self {
        let fixture = start_with_user_tier(root, user_tier);
        let client = std::sync::Arc::new(fixture.client().await);
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, session)
            .await;
        wait_for_store(&client, route, session).await;
        Self {
            fixture,
            client,
            route,
            session: session.to_owned(),
        }
    }

    /// A new connection and route for the same session, as a harness that lost its own makes.
    async fn reconnect(&mut self) {
        self.client = std::sync::Arc::new(self.fixture.client().await);
        self.route = self
            .fixture
            .open_route(
                &self.client,
                "context",
                TargetKind::ToolProvider,
                &self.session,
            )
            .await;
    }

    fn body(&self, method: &str) -> Value {
        json!({"method": method, "session_id": self.session})
    }

    async fn call(&self, body: Value) -> Result<Value, String> {
        ask(&self.client, self.route, body, EXCHANGE).await
    }

    /// Offers statements `from..to`, each a typed message of its own.
    async fn offer(&self, from: u64, to: u64) -> Value {
        let messages: Vec<Value> = (from..to)
            .map(|index| json!({"id": format!("typed-{index}"), "role": "user", "text": statement(index)}))
            .collect();
        let mut body = self.body("memory.capture");
        body["messages"] = json!(messages);
        self.call(body).await.expect("the offer is answered")
    }

    async fn next(&self) -> Result<Value, String> {
        let mut body = self.body("memory.capture.next");
        body["model"] = json!("test/model");
        self.call(body).await
    }

    fn submit_body(&self, work: &Value, answer: Value) -> Value {
        let mut body = self.body("memory.capture.submit");
        body["lease"] = work["lease"].clone();
        body["model"] = work["model"].clone();
        body["output"] = answer;
        body
    }

    /// Drains the queue as a plugin's flush does, for at most `limit`: each piece of work that is
    /// issued is answered whole. Returns what each step was told, in short.
    async fn drain(&self, limit: Duration) -> Vec<String> {
        self.drain_with(limit, &whole_answer).await
    }

    /// [`Self::drain`], with `answer` as the model's answer to each piece of work.
    async fn drain_with(
        &self,
        limit: Duration,
        answer: &(dyn Fn(&Value) -> Value + Sync),
    ) -> Vec<String> {
        let deadline = Instant::now() + limit;
        let mut steps: Vec<String> = Vec::new();
        let mut step = |told: String| match steps.last_mut() {
            Some(last) if last.starts_with(&told) => {
                let times = last[told.len()..]
                    .trim_start_matches(" x")
                    .parse()
                    .unwrap_or(1);
                *last = format!("{told} x{}", times + 1);
            }
            _ => steps.push(told),
        };
        while Instant::now() < deadline {
            let next = match self.next().await {
                Ok(next) => next,
                Err(code) => {
                    step(format!("next:{code}"));
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
            };
            match next["state"].as_str().unwrap_or("none") {
                "work" => {
                    let kind = work_kind(&next);
                    let told = match self.call(self.submit_body(&next, answer(&next))).await {
                        Ok(told) => told["state"].as_str().unwrap_or("none").to_owned(),
                        Err(code) => code,
                    };
                    step(format!("{kind}->{told}"));
                }
                "ready" => {
                    step("ready".to_owned());
                    break;
                }
                state => {
                    step(format!("next:{state}"));
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
        steps
    }

    /// For each statement of `0..count`, how many stored memories the project's explicit search
    /// reads that hold its word.
    async fn stored(&self, count: u64) -> Vec<usize> {
        use daemon::kernel_route_fixtures::read_request;
        let project = self.fixture.root().join("project");
        let read = self
            .call(read_request(
                &project,
                &self.session,
                "explicit_search",
                None,
            ))
            .await
            .expect("the read is answered");
        let rows: Vec<String> = read["rows"]
            .as_array()
            .unwrap_or_else(|| panic!("the read answers rows: {read}"))
            .iter()
            .filter(|row| row["object"]["domain_id"] == "memory")
            .map(Value::to_string)
            .collect();
        (0..count)
            .map(|index| {
                rows.iter()
                    .filter(|row| row.contains(&token(index)))
                    .count()
            })
            .collect()
    }
}

/// The counts in short: how many statements are stored 0 times, once, and more often.
fn tally(stored: &[usize]) -> String {
    let of = |wanted: fn(usize) -> bool| stored.iter().filter(|count| wanted(**count)).count();
    format!(
        "stored 0 times: {}, once: {}, more than once: {}",
        of(|count| count == 0),
        of(|count| count == 1),
        of(|count| count > 1)
    )
}

/// A list of numbers from the environment, as `3,8,15`.
fn env_list(name: &str, default: &str) -> Vec<u64> {
    std::env::var(name)
        .unwrap_or_else(|_| default.to_owned())
        .split(',')
        .filter_map(|value| value.trim().parse().ok())
        .collect()
}

impl Harness {
    /// Asks for the queue's status, and where the connection no longer answers, takes a new one.
    /// Returns the host's code for the old connection, where it had one.
    async fn revive(&mut self) -> Option<String> {
        let lost = self.call(self.body("memory.capture.status")).await.err()?;
        self.reconnect().await;
        Some(lost)
    }
}

/// `H142_STATEMENTS` (24) typed statements are offered and their one extraction is answered whole.
/// For each delay of `H142_DELAYS_MS`, a fixture of its own: that many milliseconds after the
/// submit is sent, the daemon's process is stopped for `H142_STOP_MS` (11,000, past the 10 seconds
/// that the plans of one submission share), then continued. The harness then flushes again, as at
/// its next turn. Every statement is stored once at the end, whatever the stop met.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_of_the_daemon_inside_a_submission() {
    let count = env_count("H142_STATEMENTS", 24);
    let stop = Duration::from_millis(env_count("H142_STOP_MS", 11_000));
    let mut wrong = Vec::new();
    for delay in env_list("H142_DELAYS_MS", "0,4,10,20,40,80") {
        let root = tempfile::tempdir().expect("fixture state root");
        let mut harness = Harness::start(root.path(), "stop-inside-submit").await;
        let offered = harness.offer(0, count).await;
        assert_eq!(
            offered["jobs"].as_array().map(Vec::len),
            Some(count as usize),
            "{offered}"
        );
        let work = harness.next().await.expect("the first next is answered");
        assert_eq!(work_kind(&work), "extraction", "{work}");
        let body = harness.submit_body(&work, whole_answer(&work));
        let (client, route) = (std::sync::Arc::clone(&harness.client), harness.route);
        let sent = Instant::now();
        let submit = tokio::spawn(async move {
            let told = ask(&client, route, body, EXCHANGE).await;
            (told, sent.elapsed())
        });
        tokio::time::sleep(Duration::from_millis(delay)).await;
        let stopped = Stop::of(&harness.fixture);
        let stopped_at = sent.elapsed();
        let at_stop = queue(root.path());
        tokio::time::sleep(stop).await;
        drop(stopped);
        let (told, took) = submit.await.expect("the submit task");
        let told = told.map(|told| told.to_string());
        let lost = harness.revive().await;
        let behind = queue(root.path());
        let stored_behind = harness.stored(count).await;
        let steps = harness.drain(Duration::from_secs(180)).await;
        let stored = harness.stored(count).await;
        println!(
            "STOPWAIT submit of {count} statements, stopped {stopped_at:?} after the send for {stop:?}: queue at the stop {at_stop:?}; the submit was told {told:?} after {took:?}; the connection behind the stop: {lost:?}; queue behind the submit {behind:?}, {}; the next flush: {steps:?}; queue at the end {:?}, {}",
            tally(&stored_behind),
            queue(root.path()),
            tally(&stored)
        );
        if stored.iter().any(|count| *count != 1) {
            wrong.push(format!("delay {delay} ms: {stored:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a statement is not stored once: {wrong:?}"
    );
}

/// Three typed statements whose extraction is issued, then the daemon's process stopped for
/// `H142_LEASE_STOP_S` seconds (185, past the lease of 180) with the answer in the harness's hand,
/// and the answer submitted under the first lease once the process runs again. The harness then
/// flushes again. Every statement is stored once at the end.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "three minutes and more: a capture lease lasts 180 seconds"]
async fn a_stop_of_the_daemon_between_the_work_and_its_answer() {
    let count = 3;
    let stop = Duration::from_secs(env_count("H142_LEASE_STOP_S", 185));
    let root = tempfile::tempdir().expect("fixture state root");
    let mut harness = Harness::start(root.path(), "stop-across-lease").await;
    harness.offer(0, count).await;
    let work = harness.next().await.expect("the first next is answered");
    assert_eq!(work_kind(&work), "extraction", "{work}");
    let stopped = Stop::of(&harness.fixture);
    tokio::time::sleep(stop).await;
    drop(stopped);
    let lost = harness.revive().await;
    let told = harness
        .call(harness.submit_body(&work, whole_answer(&work)))
        .await
        .map(|told| told.to_string());
    let behind = queue(root.path());
    let stored_behind = harness.stored(count).await;
    let began = Instant::now();
    let steps = harness.drain(Duration::from_secs(300)).await;
    let stored = harness.stored(count).await;
    println!(
        "STOPWAIT lease: stopped for {stop:?} between the work and its answer; the connection behind the stop: {lost:?}; the answer under the first lease was told {told:?}; queue behind it {behind:?}, {}; the next flush took {:?}: {steps:?}; queue at the end {:?}, {}",
        tally(&stored_behind),
        began.elapsed(),
        queue(root.path()),
        tally(&stored)
    );
    assert!(stored.iter().all(|count| *count == 1), "{stored:?}");
}

/// A stop of the fixture's process, which this test started. It ends when this is dropped, also
/// where the test fails in between, so the fixture's shutdown finds a process that runs.
struct Stop<'a>(&'a FixtureProcess);

impl<'a> Stop<'a> {
    fn of(fixture: &'a FixtureProcess) -> Self {
        signal(fixture, "-STOP");
        Self(fixture)
    }
}

impl Drop for Stop<'_> {
    fn drop(&mut self) {
        let _ = std::process::Command::new("kill")
            .args(["-CONT", &self.0.pid().to_string()])
            .status();
    }
}

/// Three typed statements are offered. For each delay of `H142_DELAYS_MS`, a fixture of its own:
/// that many milliseconds after the harness's `memory.capture.next` is sent, the daemon's process
/// is stopped for `H142_STOP_MS` (31,000, past the 30 seconds the plugins give one exchange), then
/// continued. The harness then flushes again, as at its next turn, and the test prints how long
/// that flush is told `pending` before the work is issued again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_of_the_daemon_inside_a_claim() {
    let count = 3;
    let stop = Duration::from_millis(env_count("H142_STOP_MS", 31_000));
    let mut wrong = Vec::new();
    for delay in env_list("H142_DELAYS_MS", "0,5,15") {
        let root = tempfile::tempdir().expect("fixture state root");
        let mut harness = Harness::start(root.path(), "stop-inside-claim").await;
        harness.offer(0, count).await;
        let mut body = harness.body("memory.capture.next");
        body["model"] = json!("test/model");
        let (client, route) = (std::sync::Arc::clone(&harness.client), harness.route);
        let sent = Instant::now();
        let claim = tokio::spawn(async move {
            let told = ask(&client, route, body, EXCHANGE).await;
            (told, sent.elapsed())
        });
        tokio::time::sleep(Duration::from_millis(delay)).await;
        let stopped = Stop::of(&harness.fixture);
        let stopped_at = sent.elapsed();
        let at_stop = queue(root.path());
        tokio::time::sleep(stop).await;
        drop(stopped);
        let (told, took) = claim.await.expect("the claim task");
        // A claim that was answered ahead of the stop holds work, which the harness answers now.
        let answered = match &told {
            Ok(work) if work_kind(work) == "extraction" => Some(
                match harness
                    .call(harness.submit_body(work, whole_answer(work)))
                    .await
                {
                    Ok(told) => told["state"].as_str().unwrap_or("none").to_owned(),
                    Err(code) => code,
                },
            ),
            _ => None,
        };
        let told = told.map(|told| format!("{} ({})", told["state"], work_kind(&told)));
        let told = format!("{told:?}, its work's answer {answered:?}");
        let lost = harness.revive().await;
        let behind = queue(root.path());
        let began = Instant::now();
        let steps = harness.drain(Duration::from_secs(300)).await;
        let flushed = began.elapsed();
        let stored = harness.stored(count).await;
        println!(
            "STOPWAIT claim, stopped {stopped_at:?} after the send for {stop:?}: queue at the stop {at_stop:?}; the claim was told {told:?} after {took:?}; the connection behind the stop: {lost:?}; queue behind the claim {behind:?}; the next flush took {flushed:?}: {steps:?}; queue at the end {:?}, {}",
            queue(root.path()),
            tally(&stored)
        );
        if stored.iter().any(|count| *count != 1) {
            wrong.push(format!("delay {delay} ms: {stored:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a statement is not stored once: {wrong:?}"
    );
}

/// The typed message that changes statement `index`.
fn correction(index: u64) -> String {
    format!(
        "Correction: the service {} listens on port {} in staging now.",
        token(index),
        5_000 + index
    )
}

/// An extraction answer in which each message that names a stored statement's service replaces
/// that statement, and each other message is a statement of its own.
fn correcting_answer(work: &Value, count: u64) -> Value {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().expect("a prompt"))
        .expect("the extraction prompt is JSON");
    let existing = prompt["existing_memories"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .expect("the prompt lists messages")
        .iter()
        .map(|message| {
            let text = message["text"].as_str().unwrap_or_default();
            let target = (0..count)
                .find(|index| text.contains(&token(*index)))
                .and_then(|index| {
                    existing
                        .iter()
                        .find(|entry| entry.to_string().contains(&token(index)))
                })
                .map(|entry| entry["id"].clone());
            let mut memory = json!({
                "category": "PROJECT_RULES",
                "content": text,
                "quote": text,
                "speaker": "user",
            });
            if let Some(target) = target {
                memory["replaces"] = target;
            }
            json!({"message_id": message["id"], "memories": [memory]})
        })
        .collect();
    json!(json!({"version": 1, "decisions": decisions}).to_string())
}

impl Harness {
    /// The project's visible memories in short: for each statement of `0..count`, how many
    /// memories hold its word, how many of them hold its first port and how many its corrected one.
    async fn state(&self, count: u64) -> Vec<(usize, usize, usize)> {
        use daemon::kernel_route_fixtures::read_request;
        let project = self.fixture.root().join("project");
        let read = self
            .call(read_request(
                &project,
                &self.session,
                "explicit_search",
                None,
            ))
            .await
            .expect("the read is answered");
        let rows: Vec<String> = read["rows"]
            .as_array()
            .unwrap_or_else(|| panic!("the read answers rows: {read}"))
            .iter()
            .filter(|row| row["object"]["domain_id"] == "memory")
            .map(Value::to_string)
            .collect();
        (0..count)
            .map(|index| {
                let of: Vec<&String> = rows
                    .iter()
                    .filter(|row| row.contains(&token(index)))
                    .collect();
                let holds = |port: u64| {
                    of.iter()
                        .filter(|row| row.contains(&format!("port {port} ")))
                        .count()
                };
                (of.len(), holds(4_000 + index), holds(5_000 + index))
            })
            .collect()
    }
}

/// Commits one anchor decision and seeds one lasting memory beside it, as the tree's own judging
/// test does. Returns the memory's id. Taken from the seat h139's `own_connection_faults.rs`.
async fn seed_memory(
    fixture: &FixtureProcess,
    client: &Client,
    route: ClientRoute,
    session: &str,
) -> String {
    use daemon::kernel_route_fixtures::commit_request;
    use support::direct_host::request_json;
    let project = fixture.root().join("project");
    let anchor = json!({
        "decision_id": "anchor-decision",
        "object_id": "anchor-object",
        "domain_id": "memory",
        "decision_kind": "PROJECT_RULES",
        "payload": {"summary": "A row that gives the project its scope.", "rationale": ""},
        "source_id": "anchor-lineage",
        "source_revision": 1,
    });
    let operations = vec![json!({"op": "insert_decision", "spec": anchor})];
    let committed = request_json(
        client,
        route,
        commit_request(&project, session, "anchor", operations, vec![]),
    )
    .await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    let memory = format!("mem_{:032x}", 0x0a0a_0a0a_u64);
    let seeded = fixture.control_raw(
        format!(
            "{}\n",
            json!({"id": 100, "command": {
                "name": "memory-seed",
                "anchor": "anchor-object",
                "object_id": memory,
                "category": "PROJECT_RULES",
                "text": "Tag release 0 from the main branch only.",
            }})
        )
        .as_bytes(),
    );
    assert_eq!(seeded["ok"], true, "{seeded}");
    memory
}

/// Raises the route's `memories` authority to MODULE, which `memory_classifier.run_task` asks for,
/// and returns its generation. Taken from the seat h139's `own_connection_faults.rs`.
async fn module_authority(client: &Client, route: ClientRoute, session: &str) -> u64 {
    use sha2::{Digest, Sha256};
    use support::direct_host::request_json;
    let key = |phase: &str| {
        json!({
            "method": "authority.prepare",
            "session_id": session,
            "context_store_uuid": "h142-stop-across-waits",
            "project": "h142-stop-across-waits",
            "domain": "memories",
            "phase": phase,
        })
    };
    let begun = request_json(client, route, key("begin")).await;
    let generation = begun["authority"]["generation"]
        .as_u64()
        .unwrap_or_else(|| panic!("begin answers a generation: {begun}"));
    let mut complete = key("complete");
    complete["generation"] = json!(generation);
    complete["checksum_expected"] = json!(format!("{:x}", Sha256::digest(b"[]")));
    let completed = request_json(client, route, complete).await;
    let mut ack = key("ack");
    ack["generation"] = json!(generation);
    let acked = request_json(client, route, ack).await;
    assert_eq!(acked["authority"]["state"], "MODULE", "{completed} {acked}");
    acked["authority"]["generation"]
        .as_u64()
        .expect("the acked generation")
}

/// The budget of the held classify task, which no stop of this file reaches.
const HELD_BUDGET_MS: u64 = 900_000;

/// One `memory_classifier.run_task` under `command` over the one model `test/held`, whose caller
/// waits a minute longer than the task's budget. After `run_task` of the seat h139's
/// `own_connection_faults.rs`.
async fn held_task(
    client: &Client,
    route: ClientRoute,
    session: &str,
    generation: u64,
    memory: &str,
    command: &str,
) -> Result<String, String> {
    let budget_ms = HELD_BUDGET_MS;
    let body = json!({
        "method": "memory_classifier.run_task",
        "session_id": session,
        "task": "classify",
        "command_id": command,
        "authority_generation": generation,
        "payload": {"object_ids": [memory], "model_chain": ["test/held"], "timeout_ms": budget_ms},
    });
    let options = RequestOptions {
        timeout: Duration::from_millis(budget_ms + 60_000),
        ..RequestOptions::default()
    };
    client
        .request(
            route,
            serde_json::to_vec(&body).expect("request serializes"),
            options,
        )
        .await
        .map(|response| String::from_utf8_lossy(&response.body).into_owned())
        .map_err(|error| format!("{} ({})", error.code(), error.message()))
}

/// One classify task with a budget of 900 seconds is held at its model, and the daemon's process
/// is stopped `H142_HELD_STOPS` (3) times for `H142_HELD_STOP_MS` (29,000) milliseconds, with
/// `H142_HELD_BETWEEN_MS` (2,000) between the stops. The model then answers. The test prints what
/// the caller is told, the task's attempts and its receipt. With `H142_HELD_STOPS=0` no stop is
/// made, as the comparison. No stop ends the task: its one attempt stands open until the model
/// answers.
///
/// With and without the stops the caller is then told `memory_classifier_run_failed`, with the
/// receipt "classify producer returned output is not exactly one classify envelope": the
/// fixture's backend answers a prompt that is no summarizer's with a fixed word, which is no
/// classify envelope. So every classify task of this fixture is told failed once its model has
/// answered, held or not, as the second task of this test shows, which no test holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a minute and a half: three stops of 29 seconds"]
async fn a_classify_task_held_at_its_model_through_stops_of_the_daemon() {
    let stop = Duration::from_millis(env_count("H142_HELD_STOP_MS", 29_000));
    let stops = env_count("H142_HELD_STOPS", 3);
    let between = Duration::from_millis(env_count("H142_HELD_BETWEEN_MS", 2_000));
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = std::sync::Arc::new(fixture.client().await);
    let session = "held-through-stops";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let memory = seed_memory(&fixture, &client, route, session).await;
    let generation = module_authority(&client, route, session).await;
    assert_eq!(fixture.control(98_000, "block-next-call")["ok"], true);
    let holder = {
        let (client, memory) = (std::sync::Arc::clone(&client), memory.clone());
        tokio::spawn(async move {
            let began = Instant::now();
            let told = held_task(
                &client,
                route,
                session,
                generation,
                &memory,
                "held-through-the-stops",
            )
            .await;
            (told, began.elapsed())
        })
    };
    let began = Instant::now();
    while fixture.counters(98_001)["blocked"] != 1 {
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "the model is not held"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for _ in 0..stops {
        tokio::time::sleep(between).await;
        let stopped = Stop::of(&fixture);
        tokio::time::sleep(stop).await;
        drop(stopped);
    }
    tokio::time::sleep(between).await;
    let attempts = "SELECT 'attempt ' || attempt_index || ' model=' || model || ' terminal=' || COALESCE(terminal_kind,'none') || ' handle=' || (run_handle IS NOT NULL) || ' ended_after_ms=' || COALESCE(terminal_at_ms - dispatched_at_ms,-1) FROM memory_classifier_attempts ORDER BY generation, attempt_index";
    let receipts = "SELECT 'receipt command=' || command_id || ' state=' || state || ' terminal=' || COALESCE(terminal_kind,'none') || ' result=' || COALESCE(result_json,'none') FROM memory_classifier_receipts";
    let held = (holder.is_finished(), store_rows(root.path(), attempts));
    let released = fixture.control(98_002, "release-blocked-call");
    let told = tokio::time::timeout(Duration::from_secs(60), holder).await;
    let told = match told {
        Ok(joined) => {
            let (told, took) = joined.expect("the caller's task");
            let told = match told {
                Ok(body) => format!("ok {body}"),
                Err(error) => format!("error {error}"),
            };
            format!(
                "{} after {took:?}",
                told.chars().take(400).collect::<String>()
            )
        }
        Err(_) => "nothing inside 60 s of the release".to_owned(),
    };
    println!(
        "STOPWAIT classify: {stops} stops of {stop:?} under one classify task held at its model; ahead of the release: the caller was answered: {}, attempts {:?}; the release was answered {}; the caller was told {told}; attempts {:?}; receipts {:?}; backend {}",
        held.0,
        held.1,
        released["ok"],
        store_rows(root.path(), attempts),
        store_rows(root.path(), receipts),
        fixture.counters(98_003)
    );
    // A task that no test holds, for what the fixture's model answers a classify task at all.
    let unheld = held_task(&client, route, session, generation, &memory, "never-held").await;
    println!(
        "STOPWAIT classify: a second task, never held, was told {}; receipts {:?}",
        match unheld {
            Ok(body) => format!("ok {body}"),
            Err(error) => format!("error {error}"),
        }
        .chars()
        .take(200)
        .collect::<String>(),
        store_rows(root.path(), receipts)
    );
    drop(client);
    let output = fixture.shutdown();
    for line in output
        .stderr
        .lines()
        .filter(|line| line.contains("daemon:"))
    {
        println!(
            "STOPWAIT classify log: {}",
            line.chars().take(300).collect::<String>()
        );
    }
    assert!(
        !held.0 && held.1 == ["attempt 0 model=test/held terminal=none handle=1 ended_after_ms=-1"],
        "a stop ended the held task ahead of its model's answer: {held:?}"
    );
}

/// `H142_STATEMENTS` (12) typed statements are stored. The user then types a correction of each
/// of the first half and as many new statements, and their one extraction is answered with a
/// replacement for each correction. First with no stop, as the comparison; then, for each delay
/// of `H142_DELAYS_MS`, a fixture of its own in which the daemon's process is stopped that many
/// milliseconds after the submit is sent, for `H142_STOP_MS` (11,000), and continued, and the
/// harness flushes again. The project's visible memories at the end are those of the run with no
/// stop: each corrected statement is held once, under its new port.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_of_the_daemon_inside_a_submission_of_corrections() {
    let count = env_count("H142_STATEMENTS", 12);
    let stop = Duration::from_millis(env_count("H142_STOP_MS", 11_000));
    let delays = env_list("H142_DELAYS_MS", "0,4,10,20,40,80");
    let answer = move |work: &Value| correcting_answer(work, count);
    let mut unstopped: Option<Vec<(usize, usize, usize)>> = None;
    let mut wrong = Vec::new();
    for delay in std::iter::once(None).chain(delays.into_iter().map(Some)) {
        let root = tempfile::tempdir().expect("fixture state root");
        let mut harness = Harness::start(root.path(), "stop-inside-corrections").await;
        harness.offer(0, count).await;
        let first = harness.drain(Duration::from_secs(60)).await;
        let corrections = (0..count / 2)
            .map(|index| json!({"id": format!("fix-{index}"), "role": "user", "text": correction(index)}));
        let additions = (count..count + count / 2)
            .map(|index| json!({"id": format!("typed-{index}"), "role": "user", "text": statement(index)}));
        let mut offer = harness.body("memory.capture");
        offer["messages"] = json!(corrections.chain(additions).collect::<Vec<Value>>());
        let offered = harness
            .call(offer)
            .await
            .expect("the second offer is answered");
        let work = harness.next().await.expect("the next is answered");
        assert_eq!(work_kind(&work), "extraction", "{work}");
        if delay.is_none() {
            let prompt = work["prompt"].as_str().unwrap_or_default();
            println!(
                "STOPWAIT corrections: the first flush {first:?}; the second offer queued {} jobs; the extraction's prompt begins: {}",
                offered["jobs"].as_array().map_or(0, Vec::len),
                prompt.chars().take(900).collect::<String>()
            );
        }
        let body = harness.submit_body(&work, answer(&work));
        let (client, route) = (std::sync::Arc::clone(&harness.client), harness.route);
        let sent = Instant::now();
        let submit = tokio::spawn(async move {
            let told = ask(&client, route, body, EXCHANGE).await;
            (told, sent.elapsed())
        });
        let mut at_stop = Vec::new();
        if let Some(delay) = delay {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            let stopped = Stop::of(&harness.fixture);
            at_stop = queue(root.path());
            tokio::time::sleep(stop).await;
            drop(stopped);
        }
        let (told, took) = submit.await.expect("the submit task");
        let told = told.map(|told| told.to_string());
        let lost = harness.revive().await;
        let behind = harness.state(count + count / 2).await;
        let steps = harness.drain_with(Duration::from_secs(180), &answer).await;
        let state = harness.state(count + count / 2).await;
        println!(
            "STOPWAIT corrections, stop {:?} at {delay:?} ms after the send: queue at the stop {at_stop:?}; the submit was told {told:?} after {took:?}; the connection: {lost:?}; memories behind the submit (held, under the first port, under the new port) {behind:?}; the next flush: {steps:?}; queue at the end {:?}; memories at the end {state:?}",
            delay.map(|_| stop),
            queue(root.path())
        );
        match &unstopped {
            None => unstopped = Some(state),
            Some(expected) if *expected != state => {
                wrong.push(format!(
                    "stop at {delay:?} ms: {state:?} against {expected:?}"
                ));
            }
            Some(_) => {}
        }
    }
    assert!(
        wrong.is_empty(),
        "the memories differ from the run with no stop: {wrong:?}"
    );
}

/// The user tier with the statement reading on: each typed message held whole is read for its
/// standing statements before it is extracted.
const READING_TIER: &str = r#"{ "history_summarizer": { "model": "test/model" }, "memory": { "statement_reading": { "enabled": true } } }"#;

/// What one run of [`reading_run`] left.
struct ReadingRun {
    /// Each answer of the harness and what the daemon said to it.
    steps: Vec<String>,
    /// The capture queue at the end.
    queue: Vec<String>,
    /// The daemon's lines that name capture or a reading.
    lines: Vec<String>,
    /// How many stored memories hold the statement that the reading named.
    stored: usize,
}

/// One typed message whose standing statement the statement reading names and the extractor
/// leaves out. The first `given_back` issues of the reading are given back with the word `code`
/// (`cancelled`, as a plugin gives back the work of a flush that its session's end cut short, or
/// `provider_unavailable`, as it reports a provider's rate limit, its overload or a lost
/// connection). Each later issue is answered with the statement; for the first `stops` of them
/// the daemon's process is stopped for `stop` between the issue and the answer. The extraction is
/// answered with no memory, as by an extractor that leaves the statement out.
async fn reading_run(given_back: u64, code: &str, stops: u64, stop: Duration) -> ReadingRun {
    let said = format!(
        "We always tag releases of {} from the main branch.",
        token(900)
    );
    let message = format!("Please fix the retry test in the scheduler. {said}");
    let root = tempfile::tempdir().expect("fixture state root");
    let mut harness = Harness::start_under(root.path(), "stop-behind-reading", READING_TIER).await;
    let mut offer = harness.body("memory.capture");
    offer["messages"] = json!([{"id": "typed-900", "role": "user", "text": message}]);
    harness.call(offer).await.expect("the offer is answered");
    let reading = json!(
        json!({"statements": [{"quote": said, "holds": "lasting", "speaker": "user", "category": "PROJECT_RULES"}]})
            .to_string()
    );
    let began = Instant::now();
    let mut steps = Vec::new();
    let (mut returned, mut stopped) = (0, 0);
    while began.elapsed() < Duration::from_secs(900) && steps.len() < 40 {
        let work = match harness.next().await {
            Ok(work) => work,
            Err(code) => {
                steps.push(format!("{:?} next:{code}", began.elapsed()));
                harness.revive().await;
                continue;
            }
        };
        let kind = work_kind(&work);
        let output = match kind {
            "reading" => reading.clone(),
            "changes" => json!(r#"{"changes":[]}"#),
            "extraction" => {
                let prompt: Value =
                    serde_json::from_str(work["prompt"].as_str().expect("a prompt")).expect("JSON");
                let decisions: Vec<Value> = prompt["messages"]
                    .as_array()
                    .expect("the prompt lists messages")
                    .iter()
                    .map(|message| json!({"message_id": message["id"], "memories": []}))
                    .collect();
                json!(json!({"version": 1, "decisions": decisions}).to_string())
            }
            _ if work["state"] == "ready" => {
                steps.push(format!("{:?} ready", began.elapsed()));
                break;
            }
            _ => {
                tokio::time::sleep(Duration::from_secs(1)).await;
                continue;
            }
        };
        let mut body = harness.submit_body(&work, output);
        let mut how = "answered".to_owned();
        if kind == "reading" && returned < given_back && code == "left" {
            // The harness leaves with the work in hand, and gives nothing back: its connection ends, and it (or the
            // user's next session) dials again.
            returned += 1;
            let old = std::sync::Arc::clone(&harness.client);
            harness.reconnect().await;
            if let Ok(old) = std::sync::Arc::try_unwrap(old) {
                let _ = old.close().await;
            }
            steps.push(format!(
                "{:?} reading left with its harness, which dialed again",
                began.elapsed()
            ));
            continue;
        }
        if kind == "reading" && returned < given_back {
            returned += 1;
            body = harness.body("memory.capture.submit");
            body["lease"] = work["lease"].clone();
            body["error"] = json!(code);
            how = format!("given back as {code}");
        } else if kind == "reading" && stopped < stops {
            let held = Stop::of(&harness.fixture);
            tokio::time::sleep(stop).await;
            drop(held);
            stopped += 1;
            how = format!("answered behind a stop of {stop:?}");
            harness.revive().await;
        }
        let told = match harness.call(body).await {
            Ok(told) => told["state"].as_str().unwrap_or("none").to_owned(),
            Err(code) => code,
        };
        steps.push(format!("{:?} {kind} {how}: {told}", began.elapsed()));
    }
    let stored = harness.stored(901).await[900];
    let queue = queue(root.path());
    let Harness {
        fixture, client, ..
    } = harness;
    drop(client);
    let lines = fixture
        .shutdown()
        .stderr
        .lines()
        .filter(|line| line.contains("capture") || line.contains("reading"))
        .map(|line| line.chars().take(200).collect())
        .collect();
    ReadingRun {
        steps,
        queue,
        lines,
        stored,
    }
}

impl ReadingRun {
    fn line(&self, what: &str) -> String {
        format!(
            "STOPWAIT reading, {what}: steps {:?}; queue at the end {:?}; the daemon's lines that name capture or a reading: {:?}; memories that hold the statement the reading named: {}",
            self.steps, self.queue, self.lines, self.stored
        )
    }
}

/// The comparison: the reading is answered at its first issue, and the statement it names is
/// stored once though the extractor leaves it out.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_statement_that_its_reading_names_is_stored() {
    let run = reading_run(0, "cancelled", 0, Duration::ZERO).await;
    println!("{}", run.line("answered at its first issue"));
    assert_eq!(run.stored, 1, "{:?}", run.steps);
}

/// A provider that refuses the reading's request twice, as under a rate limit or an overload: the
/// harness gives each issue back as `provider_unavailable`, which `record_reading` says "records
/// nothing, and the reading is issued again". The provider then answers. The statement that the
/// reading names is stored once, as in the comparison.
///
/// It fails at `472741789`: `Readings::issue` has counted both issues, so the reading counts as
/// settled (`MAX_READING_ISSUES`), the message is extracted with no reading, and the statement is
/// stored 0 times, with a queue row that reads committed, no failure and no error.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_that_the_provider_refuses_twice_is_asked_again() {
    let run = reading_run(2, "provider_unavailable", 0, Duration::ZERO).await;
    println!("{}", run.line("given back twice as provider_unavailable"));
    assert_eq!(
        run.stored, 1,
        "the statement that the reading names is stored once: {:?}",
        run.steps
    );
}

/// The same with `cancelled`, as a plugin gives back the work of a flush that its session's end
/// cut short. It fails at `472741789` as the test above does.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_that_is_cancelled_twice_is_asked_again() {
    let run = reading_run(2, "cancelled", 0, Duration::ZERO).await;
    println!("{}", run.line("given back twice as cancelled"));
    assert_eq!(
        run.stored, 1,
        "the statement that the reading names is stored once: {:?}",
        run.steps
    );
}

/// The reading is answered with its statement at each issue, and for the first
/// `H142_READING_STOPS` (2) issues the daemon's process is stopped for `H142_READING_STOP_S`
/// seconds (185, past the lease of 180) between the issue and the answer, so the answer arrives
/// behind its lease. `H142_READING_CANCELS` (0) issues ahead of them are given back as
/// `cancelled`. The statement that the reading names is stored once.
///
/// It fails at `472741789` with two stops, and with one stop behind one issue given back: each
/// answer is told `stale`, and the statement is stored 0 times. With one stop alone it holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "six minutes and more: two capture leases of 180 seconds lapse"]
async fn a_reading_that_is_answered_behind_stops_of_the_daemon() {
    let stops = env_count("H142_READING_STOPS", 2);
    let stop = Duration::from_secs(env_count("H142_READING_STOP_S", 185));
    let cancels = env_count("H142_READING_CANCELS", 0);
    let run = reading_run(cancels, "cancelled", stops, stop).await;
    println!(
        "{}",
        run.line(&format!(
            "{cancels} issues given back as cancelled, then {stops} stops of {stop:?}, each between a reading's issue and its answer"
        ))
    );
    assert_eq!(
        run.stored, 1,
        "the statement that the reading names is stored once: {:?}",
        run.steps
    );
}

/// The user tier with the statement reading and the change reading on.
const CHANGE_TIER: &str = r#"{ "history_summarizer": { "model": "test/model" }, "memory": { "statement_reading": { "enabled": true, "changes": true } } }"#;

/// A statement of the user that is stored through its reading, then a typed message that changes
/// it. The model answers each statement reading with the message's standing sentence, each
/// change reading with that sentence as a sure replacement of the delivered statement, and each
/// extraction with no memory. The first `given_back` issues of the second message's change
/// reading are given back with the word `code`. Returns the steps of the second message and how
/// many visible memories hold the first statement's branch and how many the second's.
async fn change_run(given_back: u64, code: &str) -> (Vec<String>, usize, usize) {
    let first = format!(
        "We always tag releases of {} from the main branch.",
        token(900)
    );
    let second = format!(
        "From now on we tag releases of {} from the stable branch.",
        token(900)
    );
    let root = tempfile::tempdir().expect("fixture state root");
    let harness = Harness::start_under(root.path(), "change-reading", CHANGE_TIER).await;
    let mut steps = Vec::new();
    let mut returned = 0;
    for (id, said) in [("typed-1", &first), ("typed-2", &second)] {
        let mut offer = harness.body("memory.capture");
        offer["messages"] = json!([{"id": id, "role": "user", "text": format!("Please fix the retry test in the scheduler. {said}")}]);
        harness.call(offer).await.expect("the offer is answered");
        for _ in 0..12 {
            let work = harness.next().await.expect("the next is answered");
            let kind = work_kind(&work);
            let output = match kind {
                "reading" => {
                    json!({"statements": [{"quote": said, "holds": "lasting", "speaker": "user", "category": "PROJECT_RULES"}]})
                }
                "changes" => {
                    let prompt: Value =
                        serde_json::from_str(work["prompt"].as_str().expect("a prompt"))
                            .expect("JSON");
                    let delivered = prompt["delivered"][0]["id"].clone();
                    json!({"changes": [{"quote": said, "changes": delivered, "how": "replaces", "speaker": "user", "sure": true}]})
                }
                "extraction" => {
                    let prompt: Value =
                        serde_json::from_str(work["prompt"].as_str().expect("a prompt"))
                            .expect("JSON");
                    let decisions: Vec<Value> = prompt["messages"]
                        .as_array()
                        .expect("the prompt lists messages")
                        .iter()
                        .map(|message| json!({"message_id": message["id"], "memories": []}))
                        .collect();
                    json!({"version": 1, "decisions": decisions})
                }
                _ => break,
            };
            let mut body = harness.submit_body(&work, json!(output.to_string()));
            let mut how = "answered".to_owned();
            if kind == "changes" && id == "typed-2" && returned < given_back {
                returned += 1;
                body = harness.body("memory.capture.submit");
                body["lease"] = work["lease"].clone();
                body["error"] = json!(code);
                how = format!("given back as {code}");
            }
            let told = match harness.call(body).await {
                Ok(told) => told["state"].as_str().unwrap_or("none").to_owned(),
                Err(code) => code,
            };
            steps.push(format!("{id} {kind} {how}: {told}"));
        }
    }
    use daemon::kernel_route_fixtures::read_request;
    let project = harness.fixture.root().join("project");
    let read = harness
        .call(read_request(
            &project,
            &harness.session,
            "explicit_search",
            None,
        ))
        .await
        .expect("the read is answered");
    let rows: Vec<String> = read["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("the read answers rows: {read}"))
        .iter()
        .filter(|row| row["object"]["domain_id"] == "memory")
        .map(Value::to_string)
        .filter(|row| row.contains(&token(900)))
        .collect();
    let holds = |branch: &str| rows.iter().filter(|row| row.contains(branch)).count();
    (steps, holds("the main branch"), holds("the stable branch"))
}

/// The comparison: the change reading is answered at its first issue, and the statement it
/// changes gives way to the new one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_correction_that_its_change_reading_names_replaces_the_statement() {
    let (steps, old, new) = change_run(0, "cancelled").await;
    println!(
        "STOPWAIT change reading, answered at its first issue: steps {steps:?}; visible memories under the first branch: {old}, under the corrected one: {new}"
    );
    assert_eq!((old, new), (0, 1), "{steps:?}");
}

/// A provider that refuses the change reading's request twice. The provider then answers, and
/// the correction replaces the statement, as in the comparison.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_reading_that_the_provider_refuses_twice_is_asked_again() {
    let (steps, old, new) = change_run(2, "provider_unavailable").await;
    println!(
        "STOPWAIT change reading, given back twice as provider_unavailable: steps {steps:?}; visible memories under the first branch: {old}, under the corrected one: {new}"
    );
    assert_eq!(
        (old, new),
        (0, 1),
        "the correction replaces the statement: {steps:?}"
    );
}

/// A client dials the daemon while the daemon's process is stopped, for each stop of
/// `H142_SETUP_STOPS_MS` (1,500 and 2,500 milliseconds, under and over the two seconds a client
/// gives the shared-memory handshake, `CLIENT_HANDSHAKE_TIMEOUT`). The test prints what the dial
/// is told, and then how many further clients the daemon takes at once, at the stop's end and five
/// seconds later: a dial that was given up must leave its place free.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_of_the_daemon_under_a_dial() {
    let mut wrong = Vec::new();
    for stop in env_list("H142_SETUP_STOPS_MS", "1500,2500") {
        let stop = Duration::from_millis(stop);
        let root = tempfile::tempdir().expect("fixture state root");
        let harness = Harness::start(root.path(), "stop-under-dial").await;
        let file = harness.fixture.connection_file();
        // How many clients the daemon takes beside the harness's own, each kept open while the next dials.
        let places = |file: std::path::PathBuf| async move {
            let mut held = Vec::new();
            let mut last = String::new();
            while held.len() < 40 {
                match tokio::time::timeout(Duration::from_secs(5), Client::connect(&file)).await {
                    Ok(Ok(client)) => held.push(client),
                    Ok(Err(error)) => {
                        last = format!("{error}");
                        break;
                    }
                    Err(_) => {
                        last = "no answer inside 5 s".to_owned();
                        break;
                    }
                }
            }
            let taken = held.len();
            for client in held {
                let _ = client.close().await;
            }
            (taken, last)
        };
        let unstopped = places(file.clone()).await;
        let stopped = Stop::of(&harness.fixture);
        let began = Instant::now();
        let dial = {
            let file = file.clone();
            tokio::spawn(async move {
                let told = Client::connect(&file).await;
                (told, began.elapsed())
            })
        };
        tokio::time::sleep(stop).await;
        drop(stopped);
        let (told, took) = dial.await.expect("the dial's task");
        let told = match told {
            Ok(client) => {
                let _ = client.close().await;
                "connected".to_owned()
            }
            Err(error) => format!("refused: {error}"),
        };
        let at_once = places(file.clone()).await;
        tokio::time::sleep(Duration::from_secs(5)).await;
        let later = places(file.clone()).await;
        println!(
            "STOPWAIT dial under a stop of {stop:?}: the dial was told {told} after {took:?}; further clients the daemon takes at once with no stop: {unstopped:?}, at the stop's end: {at_once:?}, five seconds later: {later:?}"
        );
        if later.0 != unstopped.0 {
            wrong.push(format!("stop {stop:?}: {later:?} against {unstopped:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a dial under a stop keeps a place of the daemon: {wrong:?}"
    );
}

/// The wait status of the fixture's process once it has ended, read from `/proc` before the
/// process is reaped; `None` where it runs on past `within`.
fn ended_with(pid: u32, within: Duration) -> Option<i32> {
    let deadline = Instant::now() + within;
    loop {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
        if fields.first() == Some(&"Z") {
            return fields.last()?.parse().ok();
        }
        if Instant::now() > deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A graceful shutdown is asked of the daemon while a submission of `H142_STATEMENTS` (24) typed
/// statements is at work, and the daemon's process is stopped for `H142_SHUTDOWN_STOP_MS` (11,000,
/// past the ten seconds of the host's `shutdown_deadline`) and continued. The daemon is then
/// started again on the same data root and the harness flushes. Every statement is stored once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_of_the_daemon_inside_its_shutdown() {
    use std::io::{BufRead, Write};
    let count = env_count("H142_STATEMENTS", 24);
    let stop = Duration::from_millis(env_count("H142_SHUTDOWN_STOP_MS", 11_000));
    let mut wrong = Vec::new();
    for delay in env_list("H142_DELAYS_MS", "0,10,40") {
        let root = tempfile::tempdir().expect("fixture state root");
        let harness = Harness::start(root.path(), "stop-inside-shutdown").await;
        harness.offer(0, count).await;
        let work = harness.next().await.expect("the first next is answered");
        assert_eq!(work_kind(&work), "extraction", "{work}");
        let body = harness.submit_body(&work, whole_answer(&work));
        let (client, route) = (std::sync::Arc::clone(&harness.client), harness.route);
        let submit = tokio::spawn(async move { ask(&client, route, body, EXCHANGE).await });
        tokio::time::sleep(Duration::from_millis(delay)).await;
        // The shutdown is asked through the fixture's control socket, and a thread reads its answer.
        let control = harness.fixture.control_path();
        let asked = std::thread::spawn(move || {
            let mut stream = std::os::unix::net::UnixStream::connect(control).ok()?;
            stream
                .set_read_timeout(Some(Duration::from_secs(60)))
                .ok()?;
            let request = json!({"id": 1, "command": {"name": "graceful-shutdown"}});
            stream.write_all(format!("{request}\n").as_bytes()).ok()?;
            let mut answer = String::new();
            std::io::BufReader::new(stream)
                .read_line(&mut answer)
                .ok()?;
            Some(answer.trim().to_owned())
        });
        tokio::time::sleep(Duration::from_millis(2)).await;
        let stopped = Stop::of(&harness.fixture);
        let at_stop = queue(root.path());
        tokio::time::sleep(stop).await;
        drop(stopped);
        let told = submit
            .await
            .expect("the submit task")
            .map(|told| told.to_string());
        let asked = asked.join().expect("the thread that asks for the shutdown");
        let pid = harness.fixture.pid();
        let status = tokio::task::spawn_blocking(move || ended_with(pid, Duration::from_secs(60)))
            .await
            .expect("the wait for the daemon's end");
        let behind = queue(root.path());
        let Harness {
            mut fixture,
            client,
            ..
        } = harness;
        drop(client);
        fixture.kill();
        let again = Harness::start(root.path(), "stop-inside-shutdown").await;
        let steps = again.drain(Duration::from_secs(180)).await;
        let stored = again.stored(count).await;
        println!(
            "STOPWAIT shutdown, asked {delay} ms into a submission and stopped for {stop:?}: queue at the stop {at_stop:?}; the submit was told {told:?}; the shutdown was answered {asked:?}; the daemon's wait status {status:?}; queue behind its end {behind:?}; started again, the flush: {steps:?}; queue at the end {:?}, {}",
            queue(root.path()),
            tally(&stored)
        );
        if stored.iter().any(|count| *count != 1) {
            wrong.push(format!("delay {delay} ms: {stored:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a statement is not stored once: {wrong:?}"
    );
}

/// One typed statement on the default configuration. The first `given_back` dispatches of its
/// extraction are given back as `provider_unavailable`, as under an outage of the provider or a
/// credential that it refuses; the next dispatch is given back as `model_failed`, once; every
/// later one is answered whole. Returns the steps, the queue at the end, the answer of
/// `memory.capture.status`, and how many stored memories hold the statement.
async fn outage_run(given_back: u64) -> (Vec<String>, Vec<String>, String, usize) {
    let root = tempfile::tempdir().expect("fixture state root");
    let harness = Harness::start(root.path(), "provider-outage").await;
    harness.offer(0, 1).await;
    let began = Instant::now();
    let mut steps = Vec::new();
    let (mut returned, mut failed) = (0, false);
    // The harness flushes for `H142_OUTAGE_LIMIT_S` (900) seconds at most.
    let limit = Duration::from_secs(env_count("H142_OUTAGE_LIMIT_S", 900));
    while began.elapsed() < limit {
        let work = harness.next().await.expect("the next is answered");
        if work_kind(&work) != "extraction" {
            if work["state"] == "ready" {
                steps.push(format!("{}s ready", began.elapsed().as_secs()));
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        let (body, how) = if returned < given_back || !failed {
            let code = if returned < given_back {
                returned += 1;
                "provider_unavailable"
            } else {
                failed = true;
                "model_failed"
            };
            let mut body = harness.body("memory.capture.submit");
            body["lease"] = work["lease"].clone();
            body["error"] = json!(code);
            (body, format!("given back as {code}"))
        } else {
            (
                harness.submit_body(&work, whole_answer(&work)),
                "answered".to_owned(),
            )
        };
        let told = match harness.call(body).await {
            Ok(told) => told["state"].as_str().unwrap_or("none").to_owned(),
            Err(code) => code,
        };
        steps.push(format!(
            "{}s extraction {how}: {told}",
            began.elapsed().as_secs()
        ));
    }
    let status = harness
        .call(harness.body("memory.capture.status"))
        .await
        .map_or_else(|code| code, |status| status.to_string());
    let stored = harness.stored(1).await[0];
    (steps, queue(root.path()), status, stored)
}

/// The comparison: with no outage, one `model_failed` costs the statement one more dispatch, and
/// it is stored once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_statement_whose_model_failed_once_is_stored() {
    let (steps, queue, status, stored) = outage_run(0).await;
    println!(
        "STOPWAIT outage, no dispatch given back: steps {steps:?}; queue at the end {queue:?}; status {status}; stored {stored}"
    );
    assert_eq!(stored, 1, "{steps:?}");
}

/// Eight dispatches are given back as `provider_unavailable` first, which the wire protocol says
/// "do not consume that allowance" of failures. The model then fails once and answers from then
/// on. The statement is stored once, as in the comparison.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "five minutes: the delays between nine dispatches double from one second to 128"]
async fn a_statement_behind_a_provider_outage_survives_one_failure_of_its_model() {
    let given_back = env_count("H142_OUTAGE_DISPATCHES", 8);
    let (steps, queue, status, stored) = outage_run(given_back).await;
    println!(
        "STOPWAIT outage, {given_back} dispatches given back as provider_unavailable: steps {steps:?}; queue at the end {queue:?}; status {status}; stored {stored}"
    );
    assert_eq!(
        stored, 1,
        "the statement is stored once behind the outage: {steps:?}"
    );
}

/// A typed correction whose target moves under its frozen plan, on the default configuration.
/// One statement is stored. The user types its correction in an OpenCode session. The first
/// `given_back` dispatches of the correction's extraction are given back as
/// `provider_unavailable`. The next one is taken, and ahead of its answer a Pi session of the same
/// project corrects the same statement (to a port of its own), so the answer's replacement names
/// a statement that is gone and meets a conflict of the Kernel. Every later dispatch is answered.
/// Returns the steps, the queue at the end, the status, and how many visible memories hold the
/// statement's first port and how many the OpenCode session's corrected one.
async fn conflict_run(given_back: u64) -> (Vec<String>, Vec<String>, String, (usize, usize)) {
    let root = tempfile::tempdir().expect("fixture state root");
    let harness = Harness::start(root.path(), "conflict-behind-outage").await;
    harness.offer(0, 1).await;
    harness.drain(Duration::from_secs(60)).await;
    let mut offer = harness.body("memory.capture");
    offer["messages"] = json!([{"id": "fix-0", "role": "user", "text": correction(0)}]);
    harness.call(offer).await.expect("the offer is answered");
    let answer = |work: &Value| correcting_answer(work, 1);
    let began = Instant::now();
    let limit = Duration::from_secs(env_count("H142_OUTAGE_LIMIT_S", 900));
    let mut steps = Vec::new();
    let (mut returned, mut moved) = (0, false);
    while began.elapsed() < limit {
        let work = harness.next().await.expect("the next is answered");
        if work_kind(&work) != "extraction" {
            if work["state"] == "ready" {
                steps.push(format!("{}s ready", began.elapsed().as_secs()));
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        let mut how = "answered".to_owned();
        let body = if returned < given_back {
            returned += 1;
            how = "given back as provider_unavailable".to_owned();
            let mut body = harness.body("memory.capture.submit");
            body["lease"] = work["lease"].clone();
            body["error"] = json!("provider_unavailable");
            body
        } else {
            if !moved {
                moved = true;
                // By `H142_TARGET_MOVED_BY`, the target is withdrawn by an admission event of the fixture's control
                // (`quarantine`, `explicit_reject`) in the place of the Pi session's correction.
                let corrected = match std::env::var("H142_TARGET_MOVED_BY") {
                    Ok(event) => admission_event(&harness, &event).await,
                    Err(_) => pi_corrects(&harness).await,
                };
                how = format!("answered behind a move of its target ({corrected})");
            }
            harness.submit_body(&work, answer(&work))
        };
        let told = match harness.call(body).await {
            Ok(told) => told["state"].as_str().unwrap_or("none").to_owned(),
            Err(code) => code,
        };
        steps.push(format!(
            "{}s extraction {how}: {told}; queue behind it {:?}",
            began.elapsed().as_secs(),
            queue(root.path())
        ));
    }
    let status = harness
        .call(harness.body("memory.capture.status"))
        .await
        .map_or_else(|code| code, |status| status.to_string());
    let state = harness.state(1).await[0];
    (steps, queue(root.path()), status, (state.1, state.2))
}

/// The comparison: with no outage, the correction whose target moved under its plan is
/// planned again and stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_correction_whose_target_moved_is_planned_again() {
    let (steps, queue, status, (old, new)) = conflict_run(0).await;
    println!(
        "STOPWAIT conflict, no dispatch given back: steps {steps:?}; queue at the end {queue:?}; status {status}; visible under the first port {old}, under the corrected one {new}"
    );
    assert_eq!((old, new), (0, 1), "{steps:?}");
}

/// Eight dispatches are given back as `provider_unavailable` first. The correction is then
/// planned again and stored, as in the comparison.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "seven minutes: the delays between the dispatches double from one second to 128"]
async fn a_correction_behind_a_provider_outage_whose_target_moved_is_planned_again() {
    let given_back = env_count("H142_OUTAGE_DISPATCHES", 8);
    let (steps, queue, status, (old, new)) = conflict_run(given_back).await;
    println!(
        "STOPWAIT conflict, {given_back} dispatches given back as provider_unavailable: steps {steps:?}; queue at the end {queue:?}; status {status}; visible under the first port {old}, under the corrected one {new}"
    );
    assert_eq!(
        (old, new),
        (0, 1),
        "the correction is stored behind the outage: {steps:?}"
    );
}

/// A Pi session of the harness's project types a correction of statement 0, to port 6,000, and
/// its extraction is claimed on Pi's own queue and answered with a replacement. Returns what the
/// daemon answered the submission.
async fn pi_corrects(harness: &Harness) -> String {
    let session = "pi-corrects";
    let route = harness
        .client
        .open_route(
            host_runtime::RouteTarget {
                module_id: "context".to_owned(),
                kind: TargetKind::ToolProvider,
            },
            support::direct_host::identity(harness.fixture.root(), "pi", session),
        )
        .await
        .expect("the Pi route opens");
    let call = |body: Value| ask(&harness.client, route, body, EXCHANGE);
    let text = format!(
        "Correction: the service {} listens on port 6000 in staging now.",
        token(0)
    );
    let offer = json!({"method": "memory.capture", "session_id": session, "messages": [
        {"id": "fix-pi", "role": "user", "text": text},
    ]});
    call(offer).await.expect("Pi's offer is answered");
    let next =
        json!({"method": "memory.capture.next", "session_id": session, "model": "test/model"});
    let work = call(next).await.expect("Pi's next is answered");
    if work_kind(&work) != "extraction" {
        return format!("no work: {}", work["state"]);
    }
    let submit = json!({"method": "memory.capture.submit", "session_id": session,
        "lease": work["lease"], "model": work["model"], "output": correcting_answer(&work, 1)});
    call(submit)
        .await
        .map_or_else(|code| code, |told| told["state"].to_string())
}

/// The file named `name` under `root`, wherever it stands.
fn file_under(root: &Path, name: &str) -> Option<std::path::PathBuf> {
    let mut open = vec![root.to_path_buf()];
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(&dir).ok()?.flatten() {
            let path = entry.path();
            if path.is_dir() {
                open.push(path);
            } else if path.file_name().is_some_and(|file| file == name) {
                return Some(path);
            }
        }
    }
    None
}

/// The scene of `a_stop_of_the_daemon_inside_a_submission_of_corrections`, with another
/// connection's write lock on a store in the stop's place: `H142_STATEMENTS` (12) typed
/// statements are stored, the user types a correction of each of the first half and as many new
/// statements, and their one extraction is answered. First with no lock, as the comparison; then,
/// for the memory store and for the Kernel's store and for each delay of `H142_DELAYS_MS`, a
/// fixture of its own in which a second connection takes the store's write lock that many
/// milliseconds after the submit is sent and holds it for `H142_LOCK_MS` (7,000, past the five
/// seconds a writer waits). The harness then flushes again. The project's visible memories at
/// the end are those of the run with no lock.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_held_write_lock_of_a_store_inside_a_submission_of_corrections() {
    let count = env_count("H142_STATEMENTS", 12);
    let hold = Duration::from_millis(env_count("H142_LOCK_MS", 7_000));
    let delays = env_list("H142_DELAYS_MS", "0,5,15,30,60");
    let answer = move |work: &Value| correcting_answer(work, count);
    let cases = std::iter::once(None).chain(
        ["memory", "kernel"]
            .into_iter()
            .flat_map(|store| delays.iter().map(move |delay| Some((store, *delay)))),
    );
    let mut unlocked: Option<Vec<(usize, usize, usize)>> = None;
    let mut wrong = Vec::new();
    for case in cases {
        let root = tempfile::tempdir().expect("fixture state root");
        let mut harness = Harness::start(root.path(), "lock-inside-corrections").await;
        harness.offer(0, count).await;
        harness.drain(Duration::from_secs(60)).await;
        let corrections = (0..count / 2)
            .map(|index| json!({"id": format!("fix-{index}"), "role": "user", "text": correction(index)}));
        let additions = (count..count + count / 2)
            .map(|index| json!({"id": format!("typed-{index}"), "role": "user", "text": statement(index)}));
        let mut offer = harness.body("memory.capture");
        offer["messages"] = json!(corrections.chain(additions).collect::<Vec<Value>>());
        harness
            .call(offer)
            .await
            .expect("the second offer is answered");
        let work = harness.next().await.expect("the next is answered");
        assert_eq!(work_kind(&work), "extraction", "{work}");
        let body = harness.submit_body(&work, answer(&work));
        let (client, route) = (std::sync::Arc::clone(&harness.client), harness.route);
        let sent = Instant::now();
        let submit = tokio::spawn(async move {
            let told = ask(&client, route, body, EXCHANGE).await;
            (told, sent.elapsed())
        });
        let mut locked = "no lock".to_owned();
        if let Some((store, delay)) = case {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            let path = match store {
                "memory" => {
                    let descriptor =
                        daemon::managed_store_descriptor(root.path()).expect("descriptor");
                    let storage::StorageBackend::Sqlite { path } = &descriptor.backend else {
                        panic!("the fixture store is SQLite");
                    };
                    std::path::PathBuf::from(path.clone())
                }
                _ => file_under(root.path(), "kernel.sqlite").expect("the Kernel's store"),
            };
            let lock = rusqlite::Connection::open(&path).expect("the store opens");
            // The lock is asked for until the daemon's own write of that instant has ended.
            let mut tries = 0;
            while lock.execute_batch("BEGIN IMMEDIATE").is_err() && tries < 2_000 {
                tries += 1;
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            locked = format!(
                "the {store} store's write lock taken {:?} after the send (behind {tries} refusals) and held for {hold:?}; queue then {:?}",
                sent.elapsed(),
                queue(root.path())
            );
            tokio::time::sleep(hold).await;
            let _ = lock.execute_batch("ROLLBACK");
        }
        let (told, took) = submit.await.expect("the submit task");
        let told = told.map(|told| told.to_string());
        harness.revive().await;
        let behind = queue(root.path());
        let steps = harness.drain_with(Duration::from_secs(180), &answer).await;
        let state = harness.state(count + count / 2).await;
        println!(
            "STOPWAIT lock, {locked}: the submit was told {told:?} after {took:?}; queue behind it {behind:?}; the next flush: {steps:?}; queue at the end {:?}; memories at the end (held, under the first port, under the new port) {state:?}",
            queue(root.path())
        );
        match &unlocked {
            None => unlocked = Some(state),
            Some(expected) if *expected != state => {
                wrong.push(format!("{case:?}: {state:?} against {expected:?}"));
            }
            Some(_) => {}
        }
    }
    assert!(
        wrong.is_empty(),
        "the memories differ from the run with no lock: {wrong:?}"
    );
}

/// Records the admission event `event` (`quarantine` or `explicit_reject`) on the stored memory
/// that holds statement 0, through the fixture's control. Returns the control's answer.
async fn admission_event(harness: &Harness, event: &str) -> String {
    use daemon::kernel_route_fixtures::read_request;
    let project = harness.fixture.root().join("project");
    let read = harness
        .call(read_request(
            &project,
            &harness.session,
            "explicit_search",
            None,
        ))
        .await
        .expect("the read is answered");
    let Some(target) = read["rows"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row.to_string().contains(&token(0))))
        .map(|row| row["object"]["object_id"].clone())
    else {
        return "no stored statement".to_owned();
    };
    let request = json!({"id": 77, "command": {"name": "memory-admission", "object_id": target, "event": event}});
    let answer = harness
        .fixture
        .control_raw(format!("{request}\n").as_bytes());
    format!("{event}: {answer}")
}

/// The harness leaves twice with the reading in hand and gives nothing back, as a process that
/// ends or a connection that is lost while the reading's model works; each time a harness dials
/// again and flushes. The model then answers the reading. The statement that the reading names
/// is stored once, as in the comparison.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_whose_harness_left_twice_is_asked_again() {
    let run = reading_run(2, "left", 0, Duration::ZERO).await;
    println!("{}", run.line("left twice with its harness"));
    assert_eq!(
        run.stored, 1,
        "the statement that the reading names is stored once: {:?}",
        run.steps
    );
}
