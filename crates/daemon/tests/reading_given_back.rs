//! A statement reading or a change reading whose first two issues end with no answer of a model: the harness gives the
//! work back, or leaves with it. The reading is asked again until a model answers, so what only it names is stored.
//!
//! Each test starts the direct-host fixture's daemon process on a data root of its own, on the real clock, and stands in
//! the harness's place: it takes the work that `memory.capture.next` issues and answers it as a model would. It prints
//! what the caller was told, the capture queue's rows and how many stored memories hold the statement.
#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, TargetKind};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, wait_for_store};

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

/// The harness's side of one fixture: its connection, its route and its session.
struct Harness {
    fixture: FixtureProcess,
    client: std::sync::Arc<Client>,
    route: ClientRoute,
    session: String,
}

impl Harness {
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

impl Harness {
    /// Asks for the queue's status, and where the connection no longer answers, takes a new one.
    /// Returns the host's code for the old connection, where it had one.
    async fn revive(&mut self) -> Option<String> {
        let lost = self.call(self.body("memory.capture.status")).await.err()?;
        self.reconnect().await;
        Some(lost)
    }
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
/// connection), or with `left` the harness leaves with them. Each later issue is answered with the
/// statement. The extraction is answered with no memory, as by an extractor that leaves the
/// statement out.
async fn reading_run(given_back: u64, code: &str) -> ReadingRun {
    let said = format!(
        "We always tag releases of {} from the main branch.",
        token(900)
    );
    let message = format!("Please fix the retry test in the scheduler. {said}");
    let root = tempfile::tempdir().expect("fixture state root");
    let mut harness = Harness::start_under(root.path(), "reading-given-back", READING_TIER).await;
    let mut offer = harness.body("memory.capture");
    offer["messages"] = json!([{"id": "typed-900", "role": "user", "text": message}]);
    harness.call(offer).await.expect("the offer is answered");
    let reading = json!(
        json!({"statements": [{"quote": said, "holds": "lasting", "speaker": "user", "category": "PROJECT_RULES"}]})
            .to_string()
    );
    let began = Instant::now();
    let mut steps = Vec::new();
    let mut returned = 0;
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
    let run = reading_run(0, "cancelled").await;
    println!("{}", run.line("answered at its first issue"));
    assert_eq!(run.stored, 1, "{:?}", run.steps);
}

/// A provider that refuses the reading's request twice, as under a rate limit or an overload: the
/// harness gives each issue back as `provider_unavailable`. The provider then answers. The
/// statement that the reading names is stored once, as in the comparison.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_that_the_provider_refuses_twice_is_asked_again() {
    let run = reading_run(2, "provider_unavailable").await;
    println!("{}", run.line("given back twice as provider_unavailable"));
    assert_eq!(
        run.stored, 1,
        "the statement that the reading names is stored once: {:?}",
        run.steps
    );
}

/// The same with `cancelled`, as a plugin gives back the work of a flush that its session's end
/// cut short.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_that_is_cancelled_twice_is_asked_again() {
    let run = reading_run(2, "cancelled").await;
    println!("{}", run.line("given back twice as cancelled"));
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
                _ if work["state"] == "ready" => break,
                _ => {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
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

/// The harness leaves twice with the reading in hand and gives nothing back, as a process that
/// ends or a connection that is lost while the reading's model works; each time a harness dials
/// again and flushes. The model then answers the reading. The statement that the reading names
/// is stored once, as in the comparison.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reading_whose_harness_left_twice_is_asked_again() {
    let run = reading_run(2, "left").await;
    println!("{}", run.line("left twice with its harness"));
    assert_eq!(
        run.stored, 1,
        "the statement that the reading names is stored once: {:?}",
        run.steps
    );
}
