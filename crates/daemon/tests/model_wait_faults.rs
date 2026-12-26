//! Every wait on a model outside the History Summarizer's fold, with the model held, late or gone:
//! the block-order judging runs, `memory_classifier.run_task`, the session review's stage-1
//! classifier exchange, and memory capture's leases. Each test starts the direct-host fixture's
//! daemon process on a data root of its own, on the real clock, and prints what the daemon
//! recorded for the fault beside the time it took.
//!
//! Written by the outside seat h135 (`outside-attack-faults`) at `5416bc98a`.
#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, TargetKind};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, request_json, try_request_json, wait_for_store};

/// A count from the environment, for a run that asks for another size.
fn env_count(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn live(fixture: &FixtureProcess, id: u64, name: &str) -> bool {
    let control = fixture.control(id, name);
    assert_eq!(control["ok"], true, "{control}");
    control["result"]["live"]
        .as_bool()
        .unwrap_or_else(|| panic!("the control answers with a boolean: {control}"))
}

/// Commits one anchor decision and seeds `count` lasting memories beside it, as the tree's own
/// judging test does for one.
async fn seed_memories(
    fixture: &FixtureProcess,
    client: &Client,
    route: ClientRoute,
    session: &str,
    count: usize,
) -> Vec<String> {
    use daemon::kernel_route_fixtures::commit_request;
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
    let committed = request_json(
        client,
        route,
        commit_request(
            &project,
            session,
            "anchor",
            vec![json!({"op": "insert_decision", "spec": anchor})],
            vec![],
        ),
    )
    .await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    let mut memories = Vec::new();
    for index in 0..count {
        let memory = format!("mem_{:032x}", 0x0a0a_0a0a_u64 + index as u64);
        let seeded = fixture.control_raw(
            format!(
                "{}\n",
                json!({"id": 100 + index, "command": {
                    "name": "memory-seed",
                    "anchor": "anchor-object",
                    "object_id": memory,
                    "category": "PROJECT_RULES",
                    "text": format!("Tag release {index} from the main branch only."),
                }})
            )
            .as_bytes(),
        );
        assert_eq!(seeded["ok"], true, "{seeded}");
        memories.push(memory);
    }
    memories
}

/// The lines of the fixture's standard error that name the judging.
fn judging_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| line.contains("block order judging"))
        .collect()
}

/// How one held judging run ended.
struct HeldJudging {
    /// How long the run held its slot, from the drain that began it.
    held_for: Duration,
    /// The classes the daemon's log names for the run.
    classes: Vec<String>,
    /// The backend's counters as the run left its slot.
    counters: Value,
    /// Model calls a drain behind the ended run began.
    asked_again: u64,
}

/// One judging run whose model never answers, on a daemon of its own. The run's call waits
/// `CALL_WAIT`, 90 seconds, from its connect; the request to the host carries what is left of
/// those 90 seconds as its own deadline. The model call is held; the run ends by one of the two.
async fn held_judging_run(label: &str) -> HeldJudging {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "judging-held";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;

    assert!(!live(&fixture, 2, "block-order-judging-live"));
    assert_eq!(fixture.control(3, "block-next-call")["ok"], true);
    let drain =
        json!({"method": "memory.capture.next", "session_id": session, "model": "fixture/model"});
    let reply = request_json(&client, route, drain.clone()).await;
    assert_eq!(reply["state"], "ready", "{reply}");
    let began = Instant::now();
    while fixture.counters(4)["blocked"] != 1 {
        assert!(began.elapsed() < Duration::from_secs(20), "no judging call");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    // A second drain while the first run waits: the project holds one slot, so no second call.
    let reply = request_json(&client, route, drain.clone()).await;
    println!("JUDGING {label}: a drain while the run waits answers {reply}");
    let mut id = 10;
    let held_for = loop {
        id += 1;
        if !live(&fixture, id, "block-order-judging-live") {
            break began.elapsed();
        }
        assert!(
            began.elapsed() < Duration::from_secs(200),
            "the judging run holds its slot {:?} after its call began; counters {}",
            began.elapsed(),
            fixture.counters(id + 1_000)
        );
        tokio::time::sleep(Duration::from_millis(250)).await;
    };
    let counters = fixture.counters(5_000);
    // The model is whole again. Does a drain ask about the row once more?
    let reply = request_json(&client, route, drain.clone()).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    let after = fixture.counters(5_001);
    let released = fixture.control(5_003, "release-blocked-call");
    println!(
        "JUDGING {label}: the run left its slot {held_for:?} after the drain, counters {counters}; a drain behind it answers {reply}, counters {after}; a release of the held call is accepted: {}",
        released["result"]["accepted"]
    );
    drop(client);
    let output = fixture.shutdown();
    let classes: Vec<String> = judging_lines(&output.stderr)
        .into_iter()
        .map(|line| {
            println!("JUDGING {label}: stderr: {line}");
            line.rsplit(": ").next().unwrap_or_default().to_owned()
        })
        .collect();
    HeldJudging {
        held_for,
        classes,
        counters,
        asked_again: after["started"].as_u64().unwrap_or(0).saturating_sub(1),
    }
}

/// A judging run whose model never answers: how long the run holds its slot, the class the
/// daemon's log names, what becomes of the held call at the host, and whether a later drain asks
/// about the same row again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "two minutes: a judging call waits 90 seconds for its model"]
async fn a_judging_run_whose_model_never_answers() {
    let ended = held_judging_run("alone").await;
    println!(
        "JUDGING held for {:?}; classes {:?}; host call cancelled: {}; rows asked again behind the fault: {}",
        ended.held_for, ended.classes, ended.counters["cancelled"], ended.asked_again
    );
    assert_eq!(
        ended.counters["cancelled"], 1,
        "the held call is ended at the host"
    );
}

/// The same run `H135_JUDGING_RUNS` (16) times at once, each on a daemon of its own, with the
/// host's processors busy from the 84th to the 98th second, around the moment the two timers of
/// a call end. Every run meets the same fault; the test counts the classes the logs name.
#[test]
#[ignore = "two minutes: a judging call waits 90 seconds for its model"]
fn judging_runs_whose_model_never_answers_are_logged_under_one_class() {
    let runs = env_count("H135_JUDGING_RUNS", 16);
    let threads: Vec<_> = (0..runs)
        .map(|run| {
            std::thread::spawn(move || {
                tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("a runtime")
                    .block_on(held_judging_run(&format!("run {run}")))
            })
        })
        .collect();
    std::thread::sleep(Duration::from_secs(84));
    let busy = Busy::start();
    std::thread::sleep(Duration::from_secs(14));
    drop(busy);
    let mut classes: std::collections::BTreeMap<String, usize> = Default::default();
    for thread in threads {
        let ended = thread.join().expect("a run ends");
        *classes.entry(ended.classes.join(",")).or_default() += 1;
    }
    println!("JUDGING classes over {runs} held runs: {classes:?}");
    assert_eq!(
        classes.len(),
        1,
        "one fault, a model that never answers inside 90 seconds, is logged under {} classes: {classes:?}",
        classes.len()
    );
}

/// The rows of `sql` over the fixture's memory store, as the `sqlite3` program prints them.
fn store_rows(root: &std::path::Path, sql: &str) -> Vec<String> {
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

/// Raises the route's `memories` authority to MODULE, which `memory_classifier.run_task` asks for,
/// and returns its generation.
async fn module_authority(client: &Client, route: ClientRoute, session: &str) -> u64 {
    use sha2::{Digest, Sha256};
    let key = |phase: &str| {
        json!({
            "method": "authority.prepare",
            "session_id": session,
            "context_store_uuid": "h135-model-waits",
            "project": "h135-model-waits",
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

/// `memory_classifier.run_task` with a model that never answers. The request's `timeout_ms` is
/// its budget; the wait for the model's output is `min(600 s, what is left of the budget)` on a
/// timer of the daemon, and the request the daemon's client sends to the host carries the same
/// length as its own deadline. Each round is one command with a chain of two models: the first
/// model is held, the second would answer. The test prints what the caller is answered, how long
/// the call took, what the attempt rows of the ledger hold, and what became of the held call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_classify_task_whose_model_never_answers() {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "classify-held";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let memories = seed_memories(&fixture, &client, route, session, 2).await;
    let generation = module_authority(&client, route, session).await;
    let budget_ms = env_count("H135_CLASSIFY_BUDGET_MS", 1_500) as u64;
    let rounds = env_count("H135_CLASSIFY_ROUNDS", 24);
    let mut answers = Vec::new();
    let busy = Busy::start();
    for round in 0..rounds {
        let before = fixture.counters(20_000 + round as u64);
        assert_eq!(
            fixture.control(21_000 + round as u64, "block-next-call")["ok"],
            true
        );
        let began = Instant::now();
        let response = try_request_json(
            &client,
            route,
            json!({
                "method": "memory_classifier.run_task",
                "session_id": session,
                "task": "classify",
                "command_id": format!("held-{round}"),
                "authority_generation": generation,
                "payload": {
                    "object_ids": memories,
                    "model_chain": if env_count("H135_CLASSIFY_CHAIN", 2) == 1 { json!(["test/first"]) } else { json!(["test/first", "test/second"]) },
                    "timeout_ms": budget_ms,
                },
            }),
        )
        .await;
        let took = began.elapsed();
        // The host hands a caller the code of a failed call and no message.
        let response = match response {
            Ok(answer) => answer.to_string(),
            Err(error) => format!("error {}: {error}", error.code()),
        };
        let after = fixture.counters(22_000 + round as u64);
        let released = fixture.control(23_000 + round as u64, "release-blocked-call");
        println!(
            "CLASSIFY round {round}: took {took:?}; answered {response}; backend started {} -> {}, cancelled {} -> {}; a release behind the answer is accepted: {}",
            before["started"],
            after["started"],
            before["cancelled"],
            after["cancelled"],
            released["result"]["accepted"],
        );
        answers.push(response);
    }
    drop(busy);
    drop(client);
    let output = fixture.shutdown();
    let attempts = store_rows(
        root.path(),
        "SELECT attempt_index, model, COALESCE(terminal_kind,'(none)'), run_handle IS NOT NULL FROM memory_classifier_attempts ORDER BY dispatched_at_ms, attempt_index",
    );
    for attempt in &attempts {
        println!("CLASSIFY attempt row: {attempt}");
    }
    for receipt in store_rows(
        root.path(),
        "SELECT command_id, state, COALESCE(terminal_kind,'(none)'), result_json FROM memory_classifier_receipts ORDER BY created_at_ms",
    ) {
        println!("CLASSIFY receipt row: {receipt}");
    }
    let kinds: std::collections::BTreeMap<String, usize> =
        attempts.iter().fold(Default::default(), |mut kinds, row| {
            *kinds
                .entry(row.split('|').nth(2).unwrap_or_default().to_owned())
                .or_default() += 1;
            kinds
        });
    let messages: std::collections::BTreeMap<String, usize> =
        answers
            .iter()
            .fold(Default::default(), |mut messages, message| {
                *messages.entry(message.clone()).or_default() += 1;
                messages
            });
    println!("CLASSIFY terminal kinds over {rounds} held rounds: {kinds:?}");
    println!("CLASSIFY messages over {rounds} held rounds: {messages:#?}");
    for line in output
        .stderr
        .lines()
        .filter(|line| line.contains("classif"))
    {
        println!("CLASSIFY stderr: {line}");
    }
    assert_eq!(
        kinds.len(),
        1,
        "one fault, a model that never answers inside the budget, is recorded under {} terminal kinds: {kinds:?}",
        kinds.len()
    );
}

/// Spinning threads that keep the host's processors busy, as a build beside the daemon does.
struct Busy {
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Busy {
    /// `H135_BUSY` spinning threads; one a processor where the variable is not set.
    fn start() -> Self {
        let count = env_count(
            "H135_BUSY",
            std::thread::available_parallelism().map_or(8, |cores| cores.get()),
        );
        let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let threads = (0..count)
            .map(|_| {
                let done = std::sync::Arc::clone(&done);
                std::thread::spawn(move || {
                    while !done.load(std::sync::atomic::Ordering::Relaxed) {
                        std::hint::spin_loop();
                    }
                })
            })
            .collect();
        Self { done, threads }
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.done.store(true, std::sync::atomic::Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// The producer factory of the daemon over the fixture's host: each connect is a run of the daemon's own
/// client of the model execution, with the timeouts the daemon runs.
struct HostFactory {
    connection_file: std::path::PathBuf,
    /// The one connection the factory's runs share, as the daemon's own do behind 746a0ff96.
    own: std::sync::OnceLock<daemon::history_summarizer_producer::OwnConnection>,
}

#[async_trait::async_trait]
impl daemon::HistorySummarizerProducerFactory for HostFactory {
    async fn connect(
        &self,
        project_root: &std::path::Path,
        harness: &str,
        credential_fingerprints: &std::collections::BTreeMap<String, String>,
    ) -> Result<
        Box<dyn daemon::history_summarizer::HistorySummarizerProducerDriver + Send>,
        daemon::history_summarizer_producer::HistorySummarizerProducerError,
    > {
        use daemon::history_summarizer_producer::{
            HistorySummarizerProducer, HistorySummarizerProducerConfig, OwnConnection,
        };
        let own = self
            .own
            .get_or_init(|| OwnConnection::new(self.connection_file.clone()))
            .clone();
        Ok(Box::new(
            HistorySummarizerProducer::connect_over(
                HistorySummarizerProducerConfig {
                    credential_fingerprints: credential_fingerprints.clone(),
                    ..HistorySummarizerProducerConfig::new(project_root, harness)
                },
                own,
            )
            .await?,
        ))
    }
}

/// The session review's request to the review model (`HostExecution::complete`, which change
/// detection calls with a wait of 90 seconds and the per-memory review with its attempt's
/// deadline) with a model that never answers. The wait for the output is what is left to the
/// deadline on a timer of the daemon, and the request to the host carries the same length. The
/// test runs the request with a deadline of `H135_REVIEW_LIMIT_MS` and prints which failure the
/// review is told for each round: `Deadline` or `Transport`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_request_whose_model_never_answers() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = HostExecution::new(
        std::sync::Arc::new(HostFactory {
            connection_file: fixture.connection_file(),
            own: Default::default(),
        }),
        root.path().join("project"),
        "pi".to_owned(),
        Default::default(),
        "test/model".to_owned(),
    )
    .expect("a host route");
    let limit = Duration::from_millis(env_count("H135_REVIEW_LIMIT_MS", 1_000) as u64);
    let rounds = env_count("H135_REVIEW_ROUNDS", 64);
    let busy = Busy::start();
    let mut told: std::collections::BTreeMap<String, usize> = Default::default();
    for round in 0..rounds {
        assert_eq!(
            fixture.control(30_000 + round as u64, "block-next-call")["ok"],
            true
        );
        let session = HostExecution::child_session(&format!("h135-job-{round}"), 1, 0);
        let mut accounting = ResponseAccounting::default();
        let began = Instant::now();
        let answered = host
            .complete(
                &session,
                ("You answer one question.", "a prompt that no model answers"),
                256,
                tokio::time::Instant::now() + limit,
                ResponseAllowance::FULL,
                &mut accounting,
            )
            .await;
        let took = began.elapsed();
        let word = match answered {
            Ok(text) => format!("answered {:?}", text.stop_reason),
            Err(failure) => format!("{:?} sent={}", failure.error, failure.sent),
        };
        println!("REVIEW round {round}: took {took:?}; the review is told {word}");
        *told.entry(word).or_default() += 1;
    }
    drop(busy);
    // Each request's session is deleted by a task of its own; give the last one its time.
    tokio::time::sleep(Duration::from_secs(2)).await;
    let counters = fixture.counters(31_000);
    println!("REVIEW backend counters behind {rounds} held requests: {counters}");
    fixture.shutdown();
    println!("REVIEW what the review was told over {rounds} held rounds: {told:?}");
    assert_eq!(
        told.len(),
        1,
        "one fault, a model that never answers inside the wait, is told to the review as {} failures: {told:?}",
        told.len()
    );
}

/// Starts the fixture's daemon with `user_tier` as the user's configuration file.
fn start_with_user_tier(root: &std::path::Path, user_tier: &str) -> FixtureProcess {
    let config_home = root.join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).expect("user tier directory");
    std::fs::write(config_home.join("eidnara").join("eidnara.jsonc"), user_tier)
        .expect("user tier");
    support::direct_host::Launch::at(root.to_path_buf())
        .config_home(&config_home)
        .start()
}

const STATEMENT: &str = "Always run the tests with --locked.";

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

/// The capture queue's rows, as the store holds them.
fn capture_rows(root: &std::path::Path) -> Vec<String> {
    store_rows(
        root,
        "SELECT message_id, attempts, failures, COALESCE(last_error,'(none)'), commit_seq IS NOT NULL, abandoned_at_ms IS NOT NULL, length(text) FROM memory_capture_jobs ORDER BY rowid",
    )
}

/// The stored memories of the project that hold `statement`.
async fn stored_of(
    fixture: &FixtureProcess,
    client: &Client,
    route: ClientRoute,
    session: &str,
    statement: &str,
) -> usize {
    use daemon::kernel_route_fixtures::read_request;
    let project = fixture.root().join("project");
    let read = request_json(
        client,
        route,
        read_request(&project, session, "explicit_search", None),
    )
    .await;
    read["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("the read answers rows: {read}"))
        .iter()
        .filter(|row| row["object"]["domain_id"] == "memory" && row.to_string().contains(statement))
        .count()
}

/// One typed statement whose extraction the harness holds past the daemon's lease. The daemon
/// gives the harness `max_duration_ms` 90,000 and keeps the lease 180 seconds; the plugin ends its
/// wait 120 seconds after the work is issued. The test stands in the harness's place: it takes the
/// work, answers nothing for `H135_LEASE_HOLD_S` seconds (181), then submits the whole answer
/// under the first lease, and prints what the daemon answers and records at each step.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "three minutes and more: a capture lease lasts 180 seconds"]
async fn an_extraction_answer_that_arrives_behind_its_lease() {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = start_with_user_tier(
        root.path(),
        r#"{ "history_summarizer": { "model": "test/model" } }"#,
    );
    let client = fixture.client().await;
    let session = "capture-lease";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let call = |body: Value| request_json(&client, route, body);
    let offered = call(
        json!({"method": "memory.capture", "session_id": session, "messages": [
            {"id": "typed-1", "role": "user", "text": STATEMENT},
        ]}),
    )
    .await;
    println!("LEASE offered: {offered}");
    let next =
        json!({"method": "memory.capture.next", "session_id": session, "model": "test/model"});
    let status = json!({"method": "memory.capture.status", "session_id": session});
    let first = call(next.clone()).await;
    let began = Instant::now();
    println!(
        "LEASE first work: kind={} max_duration_ms={} state={}",
        work_kind(&first),
        first["max_duration_ms"],
        first["state"]
    );
    assert_eq!(work_kind(&first), "extraction", "{first}");
    println!(
        "LEASE queue behind the issue: {:?}",
        capture_rows(root.path())
    );
    let hold = Duration::from_secs(env_count("H135_LEASE_HOLD_S", 181) as u64);
    // The polls end fifteen seconds ahead of the lease's end, so that none of them takes the work again.
    let polls_end = hold.saturating_sub(Duration::from_secs(15));
    while began.elapsed() < hold {
        let pause = if began.elapsed() + Duration::from_secs(30) < polls_end {
            Duration::from_secs(30)
        } else {
            hold.saturating_sub(began.elapsed())
        };
        tokio::time::sleep(pause).await;
        if began.elapsed() < polls_end {
            let waiting = call(next.clone()).await;
            println!(
                "LEASE at {:?}: next answers {} ; status {}",
                began.elapsed(),
                waiting["state"],
                call(status.clone()).await
            );
        }
    }
    // The model's answer arrives now, behind the lease.
    let late = call(
        json!({"method": "memory.capture.submit", "session_id": session,
        "lease": first["lease"], "model": first["model"], "output": whole_answer(&first)}),
    )
    .await;
    println!(
        "LEASE at {:?}: the late answer under the first lease is answered {late}",
        began.elapsed()
    );
    println!(
        "LEASE queue behind the late answer: {:?}",
        capture_rows(root.path())
    );
    println!(
        "LEASE stored behind the late answer: {}",
        stored_of(&fixture, &client, route, session, STATEMENT).await
    );
    // The harness drains again, as its next turn does.
    let mut dispatches = 1;
    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        let again = call(next.clone()).await;
        println!(
            "LEASE at {:?}: next answers {} ({})",
            began.elapsed(),
            again["state"],
            work_kind(&again)
        );
        if work_kind(&again) == "extraction" {
            dispatches += 1;
            let settled = call(
                json!({"method": "memory.capture.submit", "session_id": session,
                "lease": again["lease"], "model": again["model"], "output": whole_answer(&again)}),
            )
            .await;
            println!("LEASE the second answer is answered {settled}");
            break;
        }
        if again["state"] == "ready" || Instant::now() > deadline {
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    let stored = stored_of(&fixture, &client, route, session, STATEMENT).await;
    println!("LEASE queue at the end: {:?}", capture_rows(root.path()));
    println!("LEASE status at the end: {}", call(status.clone()).await);
    println!("LEASE dispatches={dispatches} stored={stored}");
    drop(client);
    fixture.shutdown();
    assert_eq!(stored, 1, "the statement is stored once");
}

/// `memory_classifier.run_task` whose caller gives up before the model answers: the caller's own
/// request deadline (`H135_CALLER_MS`, 2 s) ends ahead of the task's budget (`timeout_ms`,
/// `H135_CLASSIFY_BUDGET_MS`, here 8 s by default) while the model is held. The test prints what
/// the caller is told, what the daemon goes on to record for the command, and what a second
/// send of the same command is answered.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_classify_task_whose_caller_gives_up() {
    use host_runtime::RequestOptions;
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "classify-gone";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let memories = seed_memories(&fixture, &client, route, session, 2).await;
    let generation = module_authority(&client, route, session).await;
    let budget_ms = env_count("H135_CLASSIFY_BUDGET_MS", 8_000) as u64;
    let caller = Duration::from_millis(env_count("H135_CALLER_MS", 2_000) as u64);
    let command = json!({
        "method": "memory_classifier.run_task",
        "session_id": session,
        "task": "classify",
        "command_id": "gone-1",
        "authority_generation": generation,
        "payload": {"object_ids": memories, "model_chain": ["test/first"], "timeout_ms": budget_ms},
    });
    assert_eq!(fixture.control(40_000, "block-next-call")["ok"], true);
    let began = Instant::now();
    let first = client
        .request(
            route,
            serde_json::to_vec(&command).expect("request serializes"),
            RequestOptions {
                timeout: caller,
                ..RequestOptions::default()
            },
        )
        .await;
    println!(
        "GONE at {:?}: the caller is told {}",
        began.elapsed(),
        match &first {
            Ok(response) => String::from_utf8_lossy(&response.body).into_owned(),
            Err(error) => format!("error {}: {error}", error.code()),
        }
    );
    println!(
        "GONE backend counters as the caller gives up: {}",
        fixture.counters(40_001)
    );
    // The same command once more, while the first may still run.
    let again = try_request_json(&client, route, command.clone()).await;
    println!(
        "GONE at {:?}: the same command sent again is answered {}",
        began.elapsed(),
        match &again {
            Ok(answer) => answer.to_string(),
            Err(error) => format!("error {}: {error}", error.code()),
        }
    );
    println!(
        "GONE backend counters behind the second send: {}",
        fixture.counters(40_002)
    );
    tokio::time::sleep(Duration::from_millis(budget_ms) + Duration::from_secs(2)).await;
    let later = try_request_json(&client, route, command.clone()).await;
    println!(
        "GONE at {:?}: the same command behind the task's budget is answered {}",
        began.elapsed(),
        match &later {
            Ok(answer) => answer.to_string(),
            Err(error) => format!("error {}: {error}", error.code()),
        }
    );
    println!(
        "GONE backend counters at the end: {}",
        fixture.counters(40_003)
    );
    // The model answers at last, into a request that is gone.
    let released = fixture.control(40_004, "release-blocked-call");
    tokio::time::sleep(Duration::from_secs(1)).await;
    let answered = try_request_json(&client, route, command.clone()).await;
    println!(
        "GONE the model answers at last (release accepted: {}); the same command is then answered {}; backend counters {}",
        released["result"]["accepted"],
        match &answered {
            Ok(answer) => answer.to_string(),
            Err(error) => format!("error {}: {error}", error.code()),
        },
        fixture.counters(40_005)
    );
    let once_more = try_request_json(&client, route, command.clone()).await;
    println!(
        "GONE and once more: {}; backend counters {}",
        match &once_more {
            Ok(answer) => answer.to_string(),
            Err(error) => format!("error {}: {error}", error.code()),
        },
        fixture.counters(40_006)
    );
    drop(client);
    let output = fixture.shutdown();
    println!(
        "GONE lines of the daemon's log behind the command: {}",
        output.stderr.lines().count()
    );
    for line in output.stderr.lines() {
        println!("GONE stderr: {line}");
    }
    for row in store_rows(
        root.path(),
        "SELECT attempt_index, model, COALESCE(terminal_kind,'(none)'), run_handle IS NOT NULL FROM memory_classifier_attempts ORDER BY dispatched_at_ms, attempt_index",
    ) {
        println!("GONE attempt row: {row}");
    }
    for row in store_rows(
        root.path(),
        "SELECT command_id, state, generation, COALESCE(terminal_kind,'(none)'), COALESCE(result_json,'(none)') FROM memory_classifier_receipts ORDER BY created_at_ms",
    ) {
        println!("GONE receipt row: {row}");
    }
}

/// Eight `memory_classifier.run_task` commands whose callers gave up while the model was held,
/// and a ninth model call of the daemon behind them. The host's model execution runs eight
/// backend processes at once (`MAX_BACKEND_PROCESSES`); a run admitted beyond them stays queued.
/// Each command's caller ends its request after `H135_CALLER_MS` (1 s); the task's own budget
/// is `H135_CLASSIFY_BUDGET_MS` (4 s). Behind the budget the test asks the review's host route
/// for one answer from a model that answers at once, with a wait of `H135_REVIEW_LIMIT_MS` (5 s).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn classify_tasks_whose_callers_gave_up_keep_their_model_calls() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use host_runtime::RequestOptions;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "classify-orphans";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let memories = seed_memories(&fixture, &client, route, session, 2).await;
    let generation = module_authority(&client, route, session).await;
    let budget_ms = env_count("H135_CLASSIFY_BUDGET_MS", 4_000) as u64;
    let caller = Duration::from_millis(env_count("H135_CALLER_MS", 1_000) as u64);
    let orphans = env_count("H135_ORPHANS", 8);
    for orphan in 0..orphans {
        assert_eq!(
            fixture.control(50_000 + orphan as u64, "block-next-call")["ok"],
            true
        );
        let command = json!({
            "method": "memory_classifier.run_task",
            "session_id": session,
            "task": "classify",
            "command_id": format!("orphan-{orphan}"),
            "authority_generation": generation,
            "payload": {"object_ids": memories, "model_chain": ["test/first"], "timeout_ms": budget_ms},
        });
        let told = client
            .request(
                route,
                serde_json::to_vec(&command).expect("request serializes"),
                RequestOptions {
                    timeout: caller,
                    ..RequestOptions::default()
                },
            )
            .await;
        println!(
            "ORPHAN command {orphan}: the caller is told {}",
            match &told {
                Ok(response) => String::from_utf8_lossy(&response.body).into_owned(),
                Err(error) => format!("error {}", error.code()),
            }
        );
    }
    // Every task's budget has passed.
    tokio::time::sleep(Duration::from_millis(budget_ms) + Duration::from_secs(2)).await;
    let held = fixture.counters(51_000);
    println!("ORPHAN backend counters behind every task's budget: {held}");
    // What the host's status says of the calls nobody waits on.
    let status = client.host_status().await.expect("the host's status");
    let block = status.metrics["components"]
        .as_object()
        .and_then(|components| {
            components
                .iter()
                .find(|(name, _)| name.contains("model"))
                .map(|(name, block)| format!("{name}: {block}"))
        })
        .unwrap_or_else(|| {
            format!(
                "no model execution block among {:?}",
                status.metrics["components"]
                    .as_object()
                    .map(|components| components.keys().collect::<Vec<_>>())
            )
        });
    println!(
        "ORPHAN the host's status of its model execution: {}",
        block.chars().take(700).collect::<String>()
    );
    let host = HostExecution::new(
        std::sync::Arc::new(HostFactory {
            connection_file: fixture.connection_file(),
            own: Default::default(),
        }),
        root.path().join("project"),
        "pi".to_owned(),
        Default::default(),
        "test/model".to_owned(),
    )
    .expect("a host route");
    let limit = Duration::from_millis(env_count("H135_REVIEW_LIMIT_MS", 5_000) as u64);
    let mut accounting = ResponseAccounting::default();
    let began = Instant::now();
    let answered = host
        .complete(
            &HostExecution::child_session("h135-behind-the-orphans", 1, 0),
            (
                "You answer one question.",
                "a prompt that the model answers at once",
            ),
            256,
            tokio::time::Instant::now() + limit,
            ResponseAllowance::FULL,
            &mut accounting,
        )
        .await;
    let word = match &answered {
        Ok(text) => format!("an answer of {} bytes", text.text.len()),
        Err(failure) => format!("{:?} sent={}", failure.error, failure.sent),
    };
    let after = fixture.counters(51_001);
    println!(
        "ORPHAN a review request behind them: took {:?}; the review is told {word}; backend counters {after}",
        began.elapsed()
    );
    drop(client);
    fixture.shutdown();
    let open = store_rows(
        root.path(),
        "SELECT count(*) FROM memory_classifier_attempts WHERE terminal_kind IS NULL",
    );
    let receipts = store_rows(
        root.path(),
        "SELECT state, count(*) FROM memory_classifier_receipts GROUP BY state",
    );
    println!("ORPHAN attempt rows with no terminal: {open:?}; receipts by state: {receipts:?}");
    assert_eq!(
        held["cancelled"].as_u64(),
        Some(orphans as u64),
        "{orphans} tasks whose budget of {budget_ms} ms has passed still hold their model calls: {held}"
    );
    assert!(
        answered.is_ok(),
        "a model call of the daemon behind {orphans} such tasks is told {word}"
    );
}

/// A typed message whose statement reading and change reading the harness takes and never
/// answers: each lease lapses after 180 seconds. The test stands in the harness's place with
/// the user's `memory.statement_reading` on, stores one statement first so that a change reading
/// has a delivered statement to show, offers a second message, takes every work the daemon hands
/// out for it and answers none of the readings, and prints the kind of each work, when it was
/// issued, and when the message's extraction is issued at last.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "thirteen minutes: four capture leases of 180 seconds lapse"]
async fn readings_that_are_never_answered_delay_the_extraction() {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = start_with_user_tier(
        root.path(),
        r#"{ "history_summarizer": { "model": "test/model" }, "memory": { "statement_reading": { "enabled": true, "changes": true } } }"#,
    );
    let client = fixture.client().await;
    let session = "capture-readings";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let call = |body: Value| request_json(&client, route, body);
    let next =
        json!({"method": "memory.capture.next", "session_id": session, "model": "test/model"});
    let status = json!({"method": "memory.capture.status", "session_id": session});
    let submit = |work: &Value, output: Value| {
        json!({"method": "memory.capture.submit", "session_id": session,
            "lease": work["lease"], "model": work["model"], "output": output})
    };
    // The first message: every reading answered with nothing, the extraction answered whole.
    let offered = call(
        json!({"method": "memory.capture", "session_id": session, "messages": [
            {"id": "typed-1", "role": "user", "text": STATEMENT},
        ]}),
    )
    .await;
    println!("READINGS first message offered: {offered}");
    for _ in 0..8 {
        let work = call(next.clone()).await;
        let kind = work_kind(&work);
        let output = match kind {
            "reading" => json!(r#"{"statements":[]}"#),
            "changes" => json!(r#"{"changes":[]}"#),
            "extraction" => whole_answer(&work),
            _ => break,
        };
        let settled = call(submit(&work, output)).await;
        println!(
            "READINGS first message: {kind} answered, the daemon says {}",
            settled["state"]
        );
    }
    println!(
        "READINGS stored of the first message: {}; queue {:?}",
        stored_of(&fixture, &client, route, session, STATEMENT).await,
        capture_rows(root.path())
    );
    // The second message: no reading is answered.
    let second = "From now on run the tests with --locked and --offline.";
    let offered = call(
        json!({"method": "memory.capture", "session_id": session, "messages": [
            {"id": "typed-2", "role": "user", "text": second},
        ]}),
    )
    .await;
    println!("READINGS second message offered: {offered}");
    let began = Instant::now();
    let limit = Duration::from_secs(env_count("H135_READINGS_LIMIT_S", 1_200) as u64);
    let mut issued = Vec::new();
    let mut held: Vec<Value> = Vec::new();
    let extraction = loop {
        let work = call(next.clone()).await;
        let kind = work_kind(&work);
        if kind == "extraction" {
            println!(
                "READINGS at {:?}: the extraction is issued",
                began.elapsed()
            );
            break Some(work);
        }
        if kind != "none" {
            println!(
                "READINGS at {:?}: {kind} issued and left unanswered; status {}",
                began.elapsed(),
                call(status.clone()).await
            );
            issued.push(kind);
            held.push(work.clone());
        } else if work["state"] == "ready" {
            println!(
                "READINGS at {:?}: the queue reads ready with no extraction",
                began.elapsed()
            );
            break None;
        }
        if began.elapsed() > limit {
            println!(
                "READINGS at {:?}: no extraction inside the limit; last answer {}",
                began.elapsed(),
                work["state"]
            );
            break None;
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    };
    // The first reading's answer arrives now, behind its lease and behind the extraction's issue.
    if let Some(first) = held.first() {
        let late = call(submit(first, json!(r#"{"statements":[]}"#))).await;
        println!("READINGS the first reading's late answer is answered {late}");
    }
    if let Some(work) = &extraction {
        let settled = call(submit(work, whole_answer(work))).await;
        println!("READINGS the extraction's answer is answered {settled}");
    }
    let stored = stored_of(&fixture, &client, route, session, second).await;
    println!(
        "READINGS works issued and never answered: {issued:?}; the extraction came {:?} after the offer; stored {stored}; queue {:?}; status {}",
        began.elapsed(),
        capture_rows(root.path()),
        call(status.clone()).await
    );
    drop(client);
    fixture.shutdown();
    assert_eq!(stored, 1, "the second message's statement is stored once");
}

/// The review's request whose caller drops it in the middle of its wait, as a cancelled pass
/// does. The request has a deadline of 30 seconds and the model is held; the test drops the
/// request after one second and prints how long the host keeps the model call behind the drop.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_request_that_is_dropped_ends_its_model_call() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = HostExecution::new(
        std::sync::Arc::new(HostFactory {
            connection_file: fixture.connection_file(),
            own: Default::default(),
        }),
        root.path().join("project"),
        "pi".to_owned(),
        Default::default(),
        "test/model".to_owned(),
    )
    .expect("a host route");
    assert_eq!(fixture.control(60_000, "block-next-call")["ok"], true);
    let mut accounting = ResponseAccounting::default();
    let session = HostExecution::child_session("h135-dropped", 1, 0);
    let request = host.complete(
        &session,
        ("You answer one question.", "a prompt that no model answers"),
        256,
        tokio::time::Instant::now() + Duration::from_secs(30),
        ResponseAllowance::FULL,
        &mut accounting,
    );
    let dropped = tokio::time::timeout(Duration::from_secs(1), request).await;
    assert!(dropped.is_err(), "the request is dropped in its wait");
    let began = Instant::now();
    let ended = loop {
        let counters = fixture.counters(60_001);
        if counters["cancelled"] == 1 {
            break Some(began.elapsed());
        }
        if began.elapsed() > Duration::from_secs(40) {
            println!("DROPPED the model call is still held 40 s behind the drop: {counters}");
            break None;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    println!(
        "DROPPED review request: the host ended its model call {ended:?} behind the drop; counters {}",
        fixture.counters(60_002)
    );
    fixture.shutdown();
    assert!(
        ended.is_some(),
        "a dropped review request keeps its model call"
    );
}

/// A judging run whose caller is gone: the harness closes its connection as soon as its
/// `memory.capture.next` is answered, and the model never answers. The test prints how long the
/// run holds its slot and what becomes of the held call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "two minutes: a judging call waits 90 seconds for its model"]
async fn a_judging_run_whose_caller_is_gone_ends_its_model_call() {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "judging-caller-gone";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;
    assert_eq!(fixture.control(3, "block-next-call")["ok"], true);
    let drain =
        json!({"method": "memory.capture.next", "session_id": session, "model": "fixture/model"});
    let reply = request_json(&client, route, drain).await;
    assert_eq!(reply["state"], "ready", "{reply}");
    let began = Instant::now();
    client
        .close()
        .await
        .expect("the harness closes its connection");
    let mut id = 10;
    let held_for = loop {
        id += 1;
        if fixture.counters(id)["blocked"] == 1
            && !live(&fixture, id + 10_000, "block-order-judging-live")
        {
            break began.elapsed();
        }
        assert!(
            began.elapsed() < Duration::from_secs(200),
            "the judging run holds its slot {:?} after its caller left; counters {}",
            began.elapsed(),
            fixture.counters(id + 20_000)
        );
        tokio::time::sleep(Duration::from_millis(250)).await;
    };
    let counters = fixture.counters(70_000);
    println!(
        "CALLER-GONE judging: the run left its slot {held_for:?} after its caller closed; counters {counters}"
    );
    let output = fixture.shutdown();
    for line in judging_lines(&output.stderr) {
        println!("CALLER-GONE stderr: {line}");
    }
    assert_eq!(
        counters["cancelled"], 1,
        "the held call is ended at the host"
    );
}

/// The session review's stage-1 classifier exchange, where the harness runs the model: the
/// daemon parks a request for the review's wait and states `max_duration_ms`, "the time left of
/// the review's wait", to the harness that pulls it. The test stands in the harness's place and
/// prints, for a request nobody pulls, one that is pulled and never answered, one whose answer
/// arrives at the stated bound, and one whose answer arrives 200 ms inside it: what the review
/// is told, what the harness's submit is answered, and whether the project's harness still counts
/// as present.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_classifier_request_that_is_answered_at_its_stated_bound() {
    use daemon::memory_reviewer::classifier::{ABSENCE_WAIT, CLASSIFY_WAIT, ClassifierExchange};
    use tokio_util::sync::CancellationToken;

    let exchange = std::sync::Arc::new(ClassifierExchange::default());
    let (project, classifier) = ("project-digest", "typesafe/classifier");
    let answers = json!({
        "changes": {"type": "bool", "probability": 0.9},
        "relation": {"type": "choice", "choice": "replaces"},
        "work_ended": {"type": "bool", "probability": 0.1},
        "strongest": {"type": "choice", "choice": "none"},
    });
    println!(
        "EXCHANGE the daemon's waits: CLASSIFY_WAIT {CLASSIFY_WAIT:?}, ABSENCE_WAIT {ABSENCE_WAIT:?}"
    );
    let park = |wait: Duration| {
        let exchange = std::sync::Arc::clone(&exchange);
        tokio::spawn(async move {
            let began = Instant::now();
            let told = exchange
                .classify(
                    project,
                    classifier,
                    "{}".to_owned(),
                    wait,
                    &CancellationToken::new(),
                )
                .await;
            (
                began.elapsed(),
                told.map(|value| value.to_string())
                    .map_err(|error| error.to_string()),
            )
        })
    };

    // Nobody pulls.
    let (took, told) = park(Duration::from_secs(2)).await.expect("the wait ends");
    println!(
        "EXCHANGE nobody pulls: the review is told {told:?} after {took:?}; present={}",
        exchange.present(project, classifier)
    );

    // Pulled at once and never answered, over a wait as long as the absence rule's.
    let review = park(ABSENCE_WAIT);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let work = exchange
        .next(project, classifier)
        .expect("the request is handed out");
    println!(
        "EXCHANGE pulled at once: max_duration_ms={} present={}",
        work.max_duration_ms,
        exchange.present(project, classifier)
    );
    let (took, told) = review.await.expect("the wait ends");
    println!(
        "EXCHANGE pulled and never answered: the review is told {told:?} after {took:?}; present={}; a submit behind the wait is taken: {}",
        exchange.present(project, classifier),
        exchange.submit(project, classifier, &work.lease, Ok(answers.clone()))
    );

    // Pulled at once; the harness ends the call at its own bound and reports the failure.
    let review = park(Duration::from_secs(3));
    tokio::time::sleep(Duration::from_millis(100)).await;
    let work = exchange
        .next(project, classifier)
        .expect("the request is handed out");
    tokio::time::sleep(Duration::from_secs(1)).await;
    let taken = exchange.submit(
        project,
        classifier,
        &work.lease,
        Err("provider_unavailable".to_owned()),
    );
    let (took, told) = review.await.expect("the wait ends");
    println!(
        "EXCHANGE the harness reports provider_unavailable 1 s into a wait of 3 s: the report is taken: {taken}; the review is told {told:?} after {took:?}; present={}",
        exchange.present(project, classifier)
    );

    // Pulled late; the answer arrives at the bound the daemon stated, and in a second run 200 ms inside it.
    for inside in [Duration::ZERO, Duration::from_millis(200)] {
        let review = park(Duration::from_secs(3));
        tokio::time::sleep(Duration::from_millis(2_000)).await;
        let work = exchange
            .next(project, classifier)
            .expect("the request is handed out");
        let stated = Duration::from_millis(work.max_duration_ms);
        tokio::time::sleep(stated.saturating_sub(inside)).await;
        let taken = exchange.submit(project, classifier, &work.lease, Ok(answers.clone()));
        let (took, told) = review.await.expect("the wait ends");
        println!(
            "EXCHANGE pulled 2 s into a wait of 3 s: max_duration_ms={}; the answer arrives {inside:?} inside it; the submit is taken: {taken}; the review is told {} after {took:?}; present={}",
            work.max_duration_ms,
            match &told {
                Ok(_) => "the answers".to_owned(),
                Err(error) => format!("{error:?}"),
            },
            exchange.present(project, classifier)
        );
    }
}

/// `memory_classifier.run_task` whose caller waits as long as the task's budget, or a little
/// longer: the caller's request deadline is `timeout_ms` plus a margin of 0, 50, 200 and 1,000
/// ms, over `H135_MARGIN_ROUNDS` (6) commands each, with the model held. Behind each command the
/// test waits two seconds and prints what the caller was told, the attempt's terminal, the
/// receipt's state, and whether the host still holds the model call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_classify_task_whose_caller_waits_as_long_as_the_budget() {
    use host_runtime::RequestOptions;
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "classify-margin";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let memories = seed_memories(&fixture, &client, route, session, 2).await;
    let generation = module_authority(&client, route, session).await;
    let budget_ms = env_count("H135_CLASSIFY_BUDGET_MS", 1_500) as u64;
    let rounds = env_count("H135_MARGIN_ROUNDS", 6);
    // With `H135_MARGIN_BUSY=1` the host's processors are busy throughout.
    let _busy = (env_count("H135_MARGIN_BUSY", 0) == 1).then(Busy::start);
    let mut left_behind = 0;
    for margin_ms in [0_u64, 50, 200, 1_000] {
        let mut told: std::collections::BTreeMap<String, usize> = Default::default();
        for round in 0..rounds {
            let id = 80_000 + margin_ms * 100 + round as u64 * 10;
            let before = fixture.counters(id);
            assert_eq!(fixture.control(id + 1, "block-next-call")["ok"], true);
            let command_id = format!("margin-{margin_ms}-{round}");
            let command = json!({
                "method": "memory_classifier.run_task",
                "session_id": session,
                "task": "classify",
                "command_id": command_id,
                "authority_generation": generation,
                "payload": {"object_ids": memories, "model_chain": ["test/first"], "timeout_ms": budget_ms},
            });
            let answered = client
                .request(
                    route,
                    serde_json::to_vec(&command).expect("request serializes"),
                    RequestOptions {
                        timeout: Duration::from_millis(budget_ms + margin_ms),
                        ..RequestOptions::default()
                    },
                )
                .await;
            let caller = match &answered {
                Ok(_) => "an answer".to_owned(),
                Err(error) => error.code().to_owned(),
            };
            tokio::time::sleep(Duration::from_secs(2)).await;
            let after = fixture.counters(id + 2);
            let held = after["started"].as_u64().unwrap_or(0)
                - before["started"].as_u64().unwrap_or(0)
                > after["cancelled"].as_u64().unwrap_or(0)
                    - before["cancelled"].as_u64().unwrap_or(0);
            if held {
                left_behind += 1;
                // Free the backend process for the rounds behind this one.
                fixture.control(id + 3, "release-blocked-call");
            }
            let row = store_rows(
                root.path(),
                &format!(
                    "SELECT COALESCE((SELECT terminal_kind FROM memory_classifier_attempts a WHERE a.operation_key = r.operation_key ORDER BY attempt_index DESC LIMIT 1),'(none)') || ' / ' || r.state || ' ' || COALESCE(r.terminal_kind,'(none)') FROM memory_classifier_receipts r WHERE r.command_id = '{command_id}'"
                ),
            )
            .join(";");
            *told
                .entry(format!(
                    "caller: {caller}; attempt / receipt: {row}; model call {}",
                    if held { "still held" } else { "ended" }
                ))
                .or_default() += 1;
        }
        println!(
            "MARGIN caller's deadline = budget {budget_ms} ms + {margin_ms} ms, {rounds} commands: {told:#?}"
        );
    }
    drop(client);
    fixture.shutdown();
    assert_eq!(
        left_behind, 0,
        "{left_behind} commands whose caller waited at least the task's whole budget left their model call behind"
    );
}

/// What the capture queue records where the harness's own bound ends a call first: the plugin
/// ends its wait 120 seconds after the work is issued and reports `model_failed` under the
/// lease, 60 seconds ahead of the lease's end. The test stands in the harness's place, with the
/// user's statement readings on, reports that word for each work the daemon hands out for one
/// typed message, and prints the kind of each work, the daemon's answer, and the queue's row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_capture_call_that_the_harness_ends_at_its_own_bound() {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = start_with_user_tier(
        root.path(),
        r#"{ "history_summarizer": { "model": "test/model" }, "memory": { "statement_reading": { "enabled": true, "changes": true } } }"#,
    );
    let client = fixture.client().await;
    let session = "capture-harness-bound";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let call = |body: Value| request_json(&client, route, body);
    let next =
        json!({"method": "memory.capture.next", "session_id": session, "model": "test/model"});
    let status = json!({"method": "memory.capture.status", "session_id": session});
    // A first message, stored, so that the second one's change reading has a statement to show.
    call(
        json!({"method": "memory.capture", "session_id": session, "messages": [
            {"id": "typed-1", "role": "user", "text": STATEMENT},
        ]}),
    )
    .await;
    for _ in 0..8 {
        let work = call(next.clone()).await;
        let output = match work_kind(&work) {
            "reading" => json!(r#"{"statements":[]}"#),
            "changes" => json!(r#"{"changes":[]}"#),
            "extraction" => whole_answer(&work),
            _ => break,
        };
        call(
            json!({"method": "memory.capture.submit", "session_id": session,
            "lease": work["lease"], "model": work["model"], "output": output}),
        )
        .await;
    }
    call(json!({"method": "memory.capture", "session_id": session, "messages": [
        {"id": "typed-2", "role": "user", "text": "From now on run the tests with --locked and --offline."},
    ]}))
    .await;
    let began = Instant::now();
    let mut works = Vec::new();
    while began.elapsed() < Duration::from_secs(env_count("H135_BOUND_S", 40) as u64) {
        let work = call(next.clone()).await;
        let kind = work_kind(&work);
        if kind == "none" {
            if work["state"] == "ready" {
                break;
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
            continue;
        }
        let settled = call(
            json!({"method": "memory.capture.submit", "session_id": session,
            "lease": work["lease"], "error": "model_failed"}),
        )
        .await;
        println!(
            "BOUND at {:?}: {kind} issued; the harness reports model_failed; the daemon answers {}; queue {:?}; status {}",
            began.elapsed(),
            settled["state"],
            capture_rows(root.path()),
            call(status.clone()).await
        );
        works.push(kind);
    }
    println!("BOUND works issued inside {:?}: {works:?}", began.elapsed());
    drop(client);
    fixture.shutdown();
}

/// Model calls of the daemon that wait in the host's queue. The host's model execution runs eight
/// backend processes at once; a run admitted beyond them is queued, and its waiter's clock runs
/// while it is queued. The test holds eight model calls of the review's host route (stand-ins
/// for eight slow calls, each with a wait of 150 seconds) and then lets a review request, a
/// classify task and a judging run wait behind them. None of the three reaches a model. The test
/// prints what each is told and what the daemon records, and then frees the eight and drains
/// again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "two minutes: a judging call waits 90 seconds for its model"]
async fn model_calls_that_wait_in_the_hosts_queue_are_recorded_as_sent() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = std::sync::Arc::new(FixtureProcess::start_folding_at(root.path().to_path_buf()));
    let client = fixture.client().await;
    let session = "queued-calls";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let memories = seed_memories(&fixture, &client, route, session, 1).await;
    let generation = module_authority(&client, route, session).await;
    let host = std::sync::Arc::new(
        HostExecution::new(
            std::sync::Arc::new(HostFactory {
                connection_file: fixture.connection_file(),
                own: Default::default(),
            }),
            root.path().join("project"),
            "pi".to_owned(),
            Default::default(),
            "test/model".to_owned(),
        )
        .expect("a host route"),
    );
    // Eight calls that hold the eight backend processes.
    let mut slow = Vec::new();
    for index in 0..8_u64 {
        assert_eq!(
            fixture.control(90_000 + index, "block-next-call")["ok"],
            true
        );
        let host = std::sync::Arc::clone(&host);
        slow.push(tokio::spawn(async move {
            let mut accounting = ResponseAccounting::default();
            host.complete(
                &HostExecution::child_session(&format!("h135-slow-{index}"), 1, 0),
                ("You answer one question.", "a prompt whose answer is slow"),
                256,
                tokio::time::Instant::now() + Duration::from_secs(150),
                ResponseAllowance::FULL,
                &mut accounting,
            )
            .await
            .map(|text| text.text.len())
        }));
        let began = Instant::now();
        while fixture.counters(90_100 + index)["blocked"] != index + 1 {
            assert!(
                began.elapsed() < Duration::from_secs(20),
                "slow call {index} did not start"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }
    println!(
        "QUEUED eight slow calls hold the backend: {}",
        fixture.counters(90_200)
    );

    // A review request behind them, with a wait of five seconds.
    let mut accounting = ResponseAccounting::default();
    let review = host
        .complete(
            &HostExecution::child_session("h135-queued-review", 1, 0),
            (
                "You answer one question.",
                "a prompt that the model would answer at once",
            ),
            256,
            tokio::time::Instant::now() + Duration::from_secs(5),
            ResponseAllowance::FULL,
            &mut accounting,
        )
        .await;
    let review_sent = match &review {
        Ok(_) => None,
        Err(failure) => Some(failure.sent),
    };
    println!(
        "QUEUED review request: told {}; backend counters {}",
        match &review {
            Ok(text) => format!("an answer of {} bytes", text.text.len()),
            Err(failure) => format!("{:?} sent={}", failure.error, failure.sent),
        },
        fixture.counters(90_201)
    );

    // A classify task behind them, with a budget of three seconds and a caller that waits it out.
    let classify = client
        .request(
            route,
            serde_json::to_vec(&json!({
                "method": "memory_classifier.run_task",
                "session_id": session,
                "task": "classify",
                "command_id": "queued-1",
                "authority_generation": generation,
                "payload": {"object_ids": memories, "model_chain": ["test/first"], "timeout_ms": 3_000},
            }))
            .expect("request serializes"),
            host_runtime::RequestOptions {
                timeout: Duration::from_secs(20),
                ..host_runtime::RequestOptions::default()
            },
        )
        .await;
    println!(
        "QUEUED classify task: the caller is told {}; attempts that count against the project's budget: {:?}; backend counters {}",
        match &classify {
            Ok(response) => String::from_utf8_lossy(&response.body).into_owned(),
            Err(error) => error.code().to_owned(),
        },
        store_rows(
            root.path(),
            "SELECT model, terminal_kind, run_handle IS NOT NULL FROM memory_classifier_attempts WHERE terminal_kind <> 'not_sent'"
        ),
        fixture.counters(90_202)
    );

    // A judging run behind them: its call waits its 90 seconds in the queue.
    let drain =
        json!({"method": "memory.capture.next", "session_id": session, "model": "fixture/model"});
    let reply = request_json(&client, route, drain.clone()).await;
    assert_eq!(reply["state"], "ready", "{reply}");
    let began = Instant::now();
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut id = 91_000;
    while live(&fixture, id, "block-order-judging-live") {
        id += 1;
        assert!(
            began.elapsed() < Duration::from_secs(200),
            "the judging run does not end"
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let behind = fixture.counters(92_000);
    println!(
        "QUEUED judging run: left its slot {:?} after the drain; backend counters {behind}",
        began.elapsed()
    );
    // The eight slow calls answer; a drain behind them asks the judging again.
    for index in 0..8_u64 {
        fixture.control(93_000 + index, "release-blocked-call");
    }
    for call in slow {
        let _ = call.await;
    }
    let reply = request_json(&client, route, drain.clone()).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    let freed = fixture.counters(94_000);
    println!("QUEUED with the backend free a drain answers {reply}; backend counters {freed}");
    let asked_again =
        freed["started"].as_u64().unwrap_or(0) - behind["started"].as_u64().unwrap_or(0);
    drop(client);
    let fixture = std::sync::Arc::into_inner(fixture).expect("the fixture's last owner");
    let output = fixture.shutdown();
    for line in judging_lines(&output.stderr) {
        println!("QUEUED stderr: {line}");
    }
    println!(
        "QUEUED the row whose judging call never reached a model is asked about again: {}",
        asked_again > 0
    );
    assert_eq!(
        review_sent,
        Some(false),
        "a review request that waited its whole time in the host's queue, and that no model received, is told to the review as sent, which change detection counts as a failure"
    );
}

/// One control command of the fixture with a wait of its own, for a `review-drain` that waits on
/// a model.
fn control_within(fixture: &FixtureProcess, id: u64, name: &str, wait: Duration) -> Value {
    use std::io::{BufRead, BufReader, Read, Write};
    let mut stream = std::os::unix::net::UnixStream::connect(fixture.control_path())
        .expect("the control socket connects");
    stream.set_read_timeout(Some(wait)).expect("a read timeout");
    stream
        .write_all(format!("{}\n", json!({"id": id, "command": {"name": name}})).as_bytes())
        .expect("the control request is written");
    let mut response = Vec::new();
    BufReader::new(stream)
        .take(64 * 1024 + 1)
        .read_until(b'\n', &mut response)
        .expect("the control answers inside the wait");
    serde_json::from_slice(&response).expect("control response JSON")
}

/// The lines of the fixture's standard error so far that name the session review.
fn review_lines(root: &std::path::Path, from: usize) -> Vec<String> {
    std::fs::read_to_string(root.join("fixture-stderr.log"))
        .unwrap_or_default()
        .lines()
        .skip(from)
        .filter(|line| line.contains("memory_reviewer"))
        .map(str::to_owned)
        .collect()
}

/// A session of one typed statement and one later message, with the user's review switch on:
/// the statement is captured and stored, the session's messages are published by a pass, and
/// the fixture's `review-drain` marks the session's end. Returns the fixture, a client and the
/// route, with the daemon's standard error going to `fixture-stderr.log` under the root.
async fn reviewed_session(
    root: &std::path::Path,
    session: &str,
) -> (FixtureProcess, Client, ClientRoute) {
    reviewed_session_with(
        root,
        session,
        r#"{ "history_summarizer": { "model": "test/model" }, "memory_reviewer": { "enabled": true } }"#,
    )
    .await
}

/// [`reviewed_session`] under `user_tier` as the user's configuration file.
async fn reviewed_session_with(
    root: &std::path::Path,
    session: &str,
    user_tier: &str,
) -> (FixtureProcess, Client, ClientRoute) {
    let config_home = root.join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).expect("user tier directory");
    std::fs::write(config_home.join("eidnara").join("eidnara.jsonc"), user_tier)
        .expect("user tier");
    let stderr = std::fs::File::create(root.join("fixture-stderr.log")).expect("a log file");
    let fixture = support::direct_host::Launch::at(root.to_path_buf())
        .config_home(&config_home)
        .stderr(std::process::Stdio::from(stderr))
        .start();
    let client = fixture.client().await;
    let route = client
        .open_route(
            host_runtime::RouteTarget {
                module_id: "context".to_owned(),
                kind: TargetKind::ToolProvider,
            },
            support::direct_host::identity(fixture.root(), "pi", session),
        )
        .await
        .expect("route opens");
    wait_for_store(&client, route, session).await;
    let stamp = 1_700_000_000_000_u64;
    let later = "From now on run the tests with --locked and --offline.";
    let rows = json!([
        {"type": "message", "id": "m1-user", "parentId": null, "message": {"role": "user", "content": STATEMENT, "timestamp": stamp}},
        {"type": "message", "id": "m1-reply", "parentId": "m1-user", "message": {"role": "assistant", "content": [{"type": "text", "text": "Understood."}],
            "api": "fixture", "provider": "fixture", "model": "deterministic",
            "usage": {"input": 100, "output": 5, "cacheRead": 0, "cacheWrite": 0, "totalTokens": 105,
                "cost": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0, "total": 0}},
            "stopReason": "stop", "timestamp": stamp + 1}},
        {"type": "message", "id": "m2-user", "parentId": "m1-reply", "message": {"role": "user", "content": later, "timestamp": stamp + 2_000}},
        {"type": "message", "id": "m2-reply", "parentId": "m2-user", "message": {"role": "assistant", "content": [{"type": "text", "text": "Noted."}],
            "api": "fixture", "provider": "fixture", "model": "deterministic",
            "usage": {"input": 120, "output": 5, "cacheRead": 0, "cacheWrite": 0, "totalTokens": 125,
                "cost": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0, "total": 0}},
            "stopReason": "stop", "timestamp": stamp + 2_001}},
    ]);
    // One pass publishes the session's messages.
    let pass = request_json(&client, route, json!({
        "kind": "transform", "boundary": null, "base_revision": "h135-review-1", "session_id": session,
        "serializer_profile": "pi", "render_config": "h135-review", "native_messages": rows,
        "usage": {"current_total_input_tokens": 2_000, "context_limit_tokens": 200_000},
    })).await;
    let began = Instant::now();
    loop {
        let report = fixture.control(7_000, "source-capture-report");
        if report["result"]["idle"] == true || began.elapsed() > Duration::from_secs(20) {
            let counts = &report["result"]["report"];
            println!(
                "SESSION pass: status {}; source capture idle={} admitted={} completed={} adapter_refused={}",
                pass["status"],
                report["result"]["idle"],
                counts["admitted"],
                counts["completed"],
                counts["adapter_refused"]
            );
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // The first message's statement, captured and stored; every other work of the queue is answered with nothing.
    let offered = request_json(
        &client,
        route,
        json!({"method": "memory.capture", "session_id": session,
        "messages": [{"id": "m1-user", "role": "user", "text": STATEMENT}]}),
    )
    .await;
    let next =
        json!({"method": "memory.capture.next", "session_id": session, "model": "test/model"});
    let mut works = Vec::new();
    for _ in 0..8 {
        let work = request_json(&client, route, next.clone()).await;
        if work["state"] != "work" {
            works.push(work["state"].to_string());
            break;
        }
        let settled = request_json(
            &client,
            route,
            json!({"method": "memory.capture.submit", "session_id": session,
            "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
        )
        .await;
        works.push(format!("{} -> {}", work_kind(&work), settled["state"]));
    }
    println!(
        "SESSION capture: offered {}; works {works:?}; status {}; stored {}",
        offered["state"],
        request_json(
            &client,
            route,
            json!({"method": "memory.capture.status", "session_id": session})
        )
        .await,
        stored_of(&fixture, &client, route, session, STATEMENT).await
    );
    (fixture, client, route)
}

/// What stands between the session review's request and a model.
#[derive(Clone, Copy, PartialEq)]
enum Behind {
    /// The model is held: each request reaches a backend process and is never answered.
    HeldModel,
    /// Eight slow calls hold the host's eight backend processes: no request reaches a model.
    FullQueue,
}

/// The session review of one ended session, drained until its receipt is written or
/// `H135_REVIEW_E2E_LIMIT_S` (720) seconds pass. Prints each line the daemon's log gains, with
/// the time since the first drain, and returns how many model calls the backend began for the
/// review and the lines of the log.
async fn session_review_behind(behind: Behind) -> (u64, Vec<String>) {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let label = if behind == Behind::HeldModel {
        "HELD"
    } else {
        "FULL-QUEUE"
    };
    let root = tempfile::tempdir().expect("fixture state root");
    let (fixture, client, _route) = reviewed_session(root.path(), "review-e2e").await;
    let fixture = std::sync::Arc::new(fixture);
    // The drained capture queue began a judging run; its one call ends before a hold is set for the review.
    let settle = Instant::now();
    while settle.elapsed() < Duration::from_secs(20)
        && (fixture.counters(8_190)["started"] == 0
            || live(&fixture, 8_191, "block-order-judging-live"))
    {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let mut slow = Vec::new();
    let stand_ins: u64 = match behind {
        Behind::HeldModel => 0,
        Behind::FullQueue => 8,
    };
    if stand_ins > 0 {
        let host = std::sync::Arc::new(
            HostExecution::new(
                std::sync::Arc::new(HostFactory {
                    connection_file: fixture.connection_file(),
                    own: Default::default(),
                }),
                root.path().join("project"),
                "pi".to_owned(),
                Default::default(),
                "test/model".to_owned(),
            )
            .expect("a host route"),
        );
        for index in 0..stand_ins {
            if index < 8 {
                assert_eq!(
                    fixture.control(8_000 + index, "block-next-call")["ok"],
                    true
                );
            }
            let host = std::sync::Arc::clone(&host);
            slow.push(tokio::spawn(async move {
                let mut accounting = ResponseAccounting::default();
                let _ = host
                    .complete(
                        &HostExecution::child_session(&format!("h135-e2e-slow-{index}"), 1, 0),
                        ("You answer one question.", "a prompt whose answer is slow"),
                        256,
                        tokio::time::Instant::now() + Duration::from_secs(900),
                        ResponseAllowance::FULL,
                        &mut accounting,
                    )
                    .await;
            }));
            let began = Instant::now();
            while index < 8 && fixture.counters(8_100 + index)["blocked"] != index + 1 {
                assert!(
                    began.elapsed() < Duration::from_secs(20),
                    "slow call {index} did not start"
                );
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
        if stand_ins > 8 {
            // The calls beyond the eighth are admitted and wait for a backend process.
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }
    let before = fixture.counters(8_200);
    let limit = Duration::from_secs(env_count("H135_REVIEW_E2E_LIMIT_S", 720) as u64);
    let began = Instant::now();
    let mut seen = 0;
    let mut lines = Vec::new();
    let mut id = 8_300;
    let covered = loop {
        if behind == Behind::HeldModel {
            // Each request of the review meets a held model call. A hold that no request takes stays for the next.
            fixture.control(id, "block-next-call");
        }
        id += 2;
        let fixture_for_drain = std::sync::Arc::clone(&fixture);
        let drained = tokio::task::spawn_blocking(move || {
            control_within(
                &fixture_for_drain,
                id + 1,
                "review-drain",
                Duration::from_secs(200),
            )
        })
        .await
        .expect("the drain answers");
        let new = review_lines(root.path(), 0);
        for line in &new[seen.min(new.len())..] {
            println!("{label} at {:?}: {line}", began.elapsed());
            lines.push(line.clone());
        }
        seen = new.len();
        if lines.iter().any(|line| line.contains("covered=true")) {
            break true;
        }
        if began.elapsed() > limit {
            println!("{label} no receipt inside {limit:?}; last drain {drained}");
            break false;
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    };
    let after = fixture.counters(9_900);
    let began_calls =
        after["started"].as_u64().unwrap_or(0) - before["started"].as_u64().unwrap_or(0);
    println!(
        "{label} the session's review ended covered={covered} {:?} after the first drain; model calls the backend began for it: {began_calls}; backend counters {before} -> {after}",
        began.elapsed()
    );
    // What the host's status says of the review behind the receipt, once its block was sampled again
    // (`H135_STATUS_WAIT_S` seconds later; not read where the variable is not set).
    let status_wait = env_count("H135_STATUS_WAIT_S", 0) as u64;
    if status_wait > 0 {
        tokio::time::sleep(Duration::from_secs(status_wait)).await;
        let status = client.host_status().await.expect("the host's status");
        let block = &status.metrics["components"]["context"]["metrics"]["memory_reviewer"];
        let block = if block.is_null() {
            status.metrics.to_string()
        } else {
            block.to_string()
        };
        println!(
            "{label} the host's status of the review {status_wait} s behind the receipt: {}",
            block.chars().take(1_400).collect::<String>()
        );
    }
    for index in 0..slow.len() as u64 {
        fixture.control(9_950 + index, "release-blocked-call");
    }
    for call in slow {
        let _ = call.await;
    }
    drop(client);
    let fixture = std::sync::Arc::into_inner(fixture).expect("the fixture's last owner");
    fixture.shutdown();
    (began_calls, lines)
}

/// The session review whose model never answers: each request waits its 90 seconds, the session
/// is asked again after one minute and after two, and behind the third failure its messages are
/// recorded covered with no answer (`docs/memory-reviewer-operations.md`, line 104). The control
/// of the test below.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "eight minutes: three requests of 90 seconds and the waits between them"]
async fn a_session_review_whose_model_never_answers_gives_the_session_up() {
    let (began, lines) = session_review_behind(Behind::HeldModel).await;
    assert!(
        lines
            .iter()
            .any(|line| line.contains("covered=true after its last attempt")),
        "{lines:#?}"
    );
    assert_eq!(began, 3, "three requests reached the model");
}

/// The session review behind a full queue: eight slow calls hold the host's backend processes,
/// so no request of the review reaches a model. "A failure counts when a request reached the
/// model" (`docs/memory-reviewer-operations.md`, line 104); a session whose requests reached none
/// is to stay uncovered and be asked again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "eight minutes: three requests of 90 seconds and the waits between them"]
async fn a_session_review_behind_a_full_queue_does_not_give_the_session_up() {
    let (began, lines) = session_review_behind(Behind::FullQueue).await;
    assert_eq!(began, 0, "no request of the review reached a model");
    assert!(
        !lines.iter().any(|line| line.contains("covered=true")),
        "the session's messages are recorded covered with no answer though no request reached a model: {lines:#?}"
    );
}

/// `memory_classifier.run_task` whose caller leaves: the caller would wait 60 seconds, the task's
/// budget is `H135_CLASSIFY_BUDGET_MS` (4 s), the model is held, and one second into the wait
/// the caller ends as `H135_LEAVES` says: `cancel` (its cancellation token, the default) or
/// `close` (its connection). The test prints what the host holds two seconds behind the budget.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_classify_task_whose_caller_leaves() {
    use host_runtime::RequestOptions;
    use tokio_util::sync::CancellationToken;
    let mut left_behind = Vec::new();
    for leaves in ["cancel", "close"] {
        let root = tempfile::tempdir().expect("fixture state root");
        let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
        let client = std::sync::Arc::new(fixture.client().await);
        let session = "classify-leaves";
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, session)
            .await;
        wait_for_store(&client, route, session).await;
        let memories = seed_memories(&fixture, &client, route, session, 2).await;
        let generation = module_authority(&client, route, session).await;
        let budget_ms = env_count("H135_CLASSIFY_BUDGET_MS", 4_000) as u64;
        assert_eq!(fixture.control(95_000, "block-next-call")["ok"], true);
        let cancel = CancellationToken::new();
        let command = serde_json::to_vec(&json!({
            "method": "memory_classifier.run_task",
            "session_id": session,
            "task": "classify",
            "command_id": format!("leaves-{leaves}"),
            "authority_generation": generation,
            "payload": {"object_ids": memories, "model_chain": ["test/first"], "timeout_ms": budget_ms},
        }))
        .expect("request serializes");
        let request = {
            let client = std::sync::Arc::clone(&client);
            let cancel = cancel.clone();
            tokio::spawn(async move {
                client
                    .request(
                        route,
                        command,
                        RequestOptions {
                            timeout: Duration::from_secs(60),
                            cancellation: Some(cancel),
                            ..RequestOptions::default()
                        },
                    )
                    .await
                    .map(|response| String::from_utf8_lossy(&response.body).into_owned())
                    .map_err(|error| error.code().to_owned())
            })
        };
        tokio::time::sleep(Duration::from_secs(1)).await;
        if leaves == "cancel" {
            cancel.cancel();
        } else {
            let _ = client.close().await;
        }
        let told = request.await.expect("the request ends");
        tokio::time::sleep(Duration::from_millis(budget_ms) + Duration::from_secs(1)).await;
        let counters = fixture.counters(95_001);
        println!(
            "LEAVES by {leaves}: the caller is told {told:?}; two seconds behind the task's budget the backend holds {counters}"
        );
        if counters["cancelled"] != 1 {
            left_behind.push(leaves);
            fixture.control(95_002, "release-blocked-call");
        }
        drop(client);
        fixture.shutdown();
        for row in store_rows(
            root.path(),
            "SELECT COALESCE((SELECT terminal_kind FROM memory_classifier_attempts a WHERE a.operation_key = r.operation_key),'(none)') || ' / ' || r.state || ' ' || COALESCE(r.terminal_kind,'(none)') FROM memory_classifier_receipts r",
        ) {
            println!("LEAVES by {leaves}: attempt / receipt: {row}");
        }
    }
    assert!(
        left_behind.is_empty(),
        "a classify task whose caller left by {left_behind:?} keeps its model call behind the task's budget"
    );
}

/// An answer that the reviewer does not take as the configured model's. The host's Pi backend
/// names an answer by the message's `responseModel` and, where that is absent, its `model`
/// (`answer_events`, `crates/host-runtime/src/model_execution/pi.rs`); pi-ai sets `responseModel`
/// where the provider's answer names another id than the request, as for an alias that the
/// provider resolves to a snapshot (`packages/pi-plugin/src/answering-model-alias.test.ts`). The
/// test prints the reviewer's verdict on such an id, then runs the session review on the
/// fixture, whose backend answers with no model id, and prints what the worker does behind the
/// answer it refused: the log's line, and whether a later drain of the still uncovered session
/// sends a request.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_under_another_model_id_closes_the_review_for_the_process() {
    use daemon::memory_reviewer::host_execution::HostExecution;

    let root = tempfile::tempdir().expect("fixture state root");
    let (fixture, client, _route) = reviewed_session(root.path(), "review-rejected").await;
    let (requested, snapshot) = ("claude-haiku-4-5", "claude-haiku-4-5-20251001");
    let host = HostExecution::new(
        std::sync::Arc::new(HostFactory {
            connection_file: fixture.connection_file(),
            own: Default::default(),
        }),
        root.path().join("project"),
        "pi".to_owned(),
        Default::default(),
        format!("anthropic/{requested}"),
    )
    .expect("a host route");
    let takes_snapshot = host.answered_by_requested(Some(snapshot));
    println!(
        "ALIAS a review of anthropic/{requested} on Pi takes an answer named {requested:?}: {}; named {snapshot:?}: {takes_snapshot}; named by no id: {}",
        host.answered_by_requested(Some(requested)),
        host.answered_by_requested(None)
    );
    // The drained capture queue began a judging run; its one call ends before the review is drained.
    let settle = Instant::now();
    while settle.elapsed() < Duration::from_secs(20)
        && (fixture.counters(96_000)["started"] == 0
            || live(&fixture, 96_001, "block-order-judging-live"))
    {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let before = fixture.counters(96_002);
    let first = control_within(&fixture, 96_003, "review-drain", Duration::from_secs(150));
    let behind_first = fixture.counters(96_004);
    for line in review_lines(root.path(), 0) {
        println!("ALIAS log behind the first drain: {line}");
    }
    let seen = review_lines(root.path(), 0).len();
    tokio::time::sleep(Duration::from_secs(2)).await;
    let second = control_within(&fixture, 96_005, "review-drain", Duration::from_secs(150));
    let behind_second = fixture.counters(96_006);
    for line in review_lines(root.path(), 0).iter().skip(seen) {
        println!("ALIAS log behind the second drain: {line}");
    }
    let calls = |from: &Value, to: &Value| {
        to["started"].as_u64().unwrap_or(0) - from["started"].as_u64().unwrap_or(0)
    };
    println!(
        "ALIAS first drain {first}: model calls {}; second drain {second}: model calls {}; the session's receipt is written: {}",
        calls(&before, &behind_first),
        calls(&behind_first, &behind_second),
        review_lines(root.path(), 0)
            .iter()
            .any(|line| line.contains("covered=true"))
    );
    // What the host's status says of the review behind the refused answer.
    fn find<'v>(value: &'v Value, key: &str) -> Option<&'v Value> {
        match value {
            Value::Object(members) => members
                .get(key)
                .or_else(|| members.values().find_map(|member| find(member, key))),
            Value::Array(items) => items.iter().find_map(|item| find(item, key)),
            _ => None,
        }
    }
    // At once, and again `H135_STATUS_WAIT_S` seconds later where that is set (the host samples the block).
    for wait in [0, env_count("H135_STATUS_WAIT_S", 0) as u64] {
        tokio::time::sleep(Duration::from_secs(wait)).await;
        let status = client.host_status().await.expect("the host's status");
        let block = find(&status.metrics, "memory_reviewer");
        println!(
            "ALIAS the host's status of the review {wait} s behind the second drain: activation_state={} memory_reviewer_state={} attempts_failed={} whole block: {}",
            block.map_or(&Value::Null, |block| &block["activation_state"]),
            block.map_or(&Value::Null, |block| &block["memory_reviewer_state"]),
            block.map_or(&Value::Null, |block| &block["attempts_failed"]),
            block.map_or_else(String::new, |block| block
                .to_string()
                .chars()
                .take(300)
                .collect())
        );
        if wait == 0 && env_count("H135_STATUS_WAIT_S", 0) == 0 {
            break;
        }
    }
    drop(client);
    fixture.shutdown();
    // The rule is a decision on record (commit 875e2bab6): an alias that a provider answers under
    // another id fails the exact comparison. The test holds what follows from one such answer.
    assert!(!takes_snapshot);
    assert_eq!(
        (
            calls(&before, &behind_first),
            calls(&behind_first, &behind_second)
        ),
        (1, 0),
        "one refused answer, and no request behind it for the session it left uncovered"
    );
}

/// A `session.send` that the host answers with a refusal. The host refuses a send, and admits no
/// run, where the harness is unavailable (its closure unverified, its probe past five seconds, a
/// credential fingerprint that no longer matches: `host-runtime/src/model_execution/mod.rs` 338
/// to 367), where a capacity is exhausted (`supervisor.rs` 523 to 526), and for the id of a
/// session it deleted (`supervisor.rs` 468). The fixture's host has no harness to lose, so the
/// test provokes the last of these: one request is answered and its session deleted, as every
/// request's is, and the same session id is sent once more. The test prints what the review is
/// told for the refused send and what the backend began. "A failure counts when a request
/// reached the model", and "one the host proves unsent" waits without counting
/// (`docs/memory-reviewer-operations.md`, line 104).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_send_that_the_host_refuses_is_told_to_the_review_as_sent() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = HostExecution::new(
        std::sync::Arc::new(HostFactory {
            connection_file: fixture.connection_file(),
            own: Default::default(),
        }),
        root.path().join("project"),
        "opencode".to_owned(),
        Default::default(),
        "test/model".to_owned(),
    )
    .expect("a host route");
    let session = HostExecution::child_session("h135-refused-send", 1, 0);
    let mut sent = Vec::new();
    for (try_, pause) in [(1, 0_u64), (2, 3), (3, 10)] {
        tokio::time::sleep(Duration::from_secs(pause)).await;
        let before = fixture.counters(97_000 + try_);
        let mut accounting = ResponseAccounting::default();
        let answered = host
            .complete(
                &session,
                ("You answer one question.", "a prompt"),
                256,
                tokio::time::Instant::now() + Duration::from_secs(10),
                ResponseAllowance::FULL,
                &mut accounting,
            )
            .await;
        let after = fixture.counters(97_100 + try_);
        let began =
            after["started"].as_u64().unwrap_or(0) - before["started"].as_u64().unwrap_or(0);
        println!(
            "REFUSED try {try_} under one session id, {pause} s behind the one before: the review is told {}; model calls the backend began for it: {began}",
            match &answered {
                Ok(text) => format!("an answer of {} bytes", text.text.len()),
                Err(failure) => format!("{:?} sent={}", failure.error, failure.sent),
            }
        );
        if let Err(failure) = answered {
            assert_eq!(began, 0, "the host refused the send");
            sent.push(failure.sent);
        }
    }
    fixture.shutdown();
    assert_eq!(
        sent.len(),
        2,
        "the host refuses the id of the session it deleted"
    );
    assert_eq!(
        sent,
        [false, false],
        "a send that the host refused, and for which the backend began nothing, is told to the review as sent"
    );
}

/// Thirty-three calls of the daemon to its own host at once. Behind 746a0ff96 the daemon's runs
/// share one connection, in a place of its own beside the sixteen of the harness sessions, so the
/// host's connections end none of them: thirty-two runs are admitted (eight at the backend, the
/// others queued) and the host refuses the thirty-third at its `session.send` (`queue_full`,
/// "active-run capacity is exhausted"). The test prints how each call ended. At `5416bc98a`, where
/// each call dialed a connection of its own, sixteen of the thirty-two ended at their connect
/// and were told to the review as unsent.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_thirty_third_call_is_refused_by_the_host_and_told_to_the_review_as_sent() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = std::sync::Arc::new(FixtureProcess::start_folding_at(root.path().to_path_buf()));
    let host = std::sync::Arc::new(
        HostExecution::new(
            std::sync::Arc::new(HostFactory {
                connection_file: fixture.connection_file(),
                own: Default::default(),
            }),
            root.path().join("project"),
            "pi".to_owned(),
            Default::default(),
            "test/model".to_owned(),
        )
        .expect("a host route"),
    );
    let mut flight = Vec::new();
    for index in 0..32_u64 {
        if index < 8 {
            assert_eq!(
                fixture.control(98_000 + index, "block-next-call")["ok"],
                true
            );
        }
        let host = std::sync::Arc::clone(&host);
        flight.push(tokio::spawn(async move {
            let mut accounting = ResponseAccounting::default();
            host.complete(
                &HostExecution::child_session(&format!("h135-flight-{index}"), 1, 0),
                ("You answer one question.", "a prompt whose answer is slow"),
                256,
                tokio::time::Instant::now() + Duration::from_secs(60),
                ResponseAllowance::FULL,
                &mut accounting,
            )
            .await
            .map(|text| text.text.len())
            .map_err(|failure| format!("{:?} sent={}", failure.error, failure.sent))
        }));
        let began = Instant::now();
        while index < 8 && fixture.counters(98_100 + index)["blocked"] != index + 1 {
            assert!(
                began.elapsed() < Duration::from_secs(20),
                "call {index} did not start"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    let before = fixture.counters(98_200);
    let mut accounting = ResponseAccounting::default();
    let began = Instant::now();
    let refused = host
        .complete(
            &HostExecution::child_session("h135-thirty-third", 1, 0),
            (
                "You answer one question.",
                "a prompt that the model would answer at once",
            ),
            256,
            tokio::time::Instant::now() + Duration::from_secs(5),
            ResponseAllowance::FULL,
            &mut accounting,
        )
        .await;
    let sent = refused.as_ref().err().map(|failure| failure.sent);
    println!(
        "CONNECTIONS the thirty-third call: took {:?}; the review is told {}; backend counters {before} -> {}",
        began.elapsed(),
        match &refused {
            Ok(text) => format!("an answer of {} bytes", text.text.len()),
            Err(failure) => format!("{:?} sent={}", failure.error, failure.sent),
        },
        fixture.counters(98_201)
    );
    for index in 0..8_u64 {
        fixture.control(98_300 + index, "release-blocked-call");
    }
    let mut ends: std::collections::BTreeMap<String, usize> = Default::default();
    for call in flight {
        let end = match call.await.expect("a call ends") {
            Ok(_) => "answered".to_owned(),
            Err(word) => word,
        };
        *ends.entry(end).or_default() += 1;
    }
    println!("CONNECTIONS the thirty-two calls in flight ended: {ends:?}");
    let fixture = std::sync::Arc::into_inner(fixture).expect("the fixture's last owner");
    fixture.shutdown();
    assert_eq!(
        ends.get("answered").copied(),
        Some(32),
        "the host admits thirty-two runs over the daemon's one connection: {ends:?}"
    );
    assert_eq!(
        sent,
        Some(false),
        "a request that the host refused to admit, and that no model received, is told to the review as sent"
    );
}

/// Two calls of the daemon on its one connection, one of which meets its time limit. Behind
/// 746a0ff96 the daemon's runs share one connection, and "a fault of the connection ends each
/// run that is on it". Each round holds two calls of the review's host route at the backend: the
/// first with a wait of `H135_NEIGHBOUR_LIMIT_MS` (2 s), which ends by one of its two timers, the
/// second with a wait of 30 seconds, whose model answers one second behind the first one's end.
/// The host is busy, as in the tests of the two names. The test prints how each call ended.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_call_that_meets_its_limit_leaves_its_neighbour_on_the_connection_its_answer() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = std::sync::Arc::new(
        HostExecution::new(
            std::sync::Arc::new(HostFactory {
                connection_file: fixture.connection_file(),
                own: Default::default(),
            }),
            root.path().join("project"),
            "opencode".to_owned(),
            Default::default(),
            "test/model".to_owned(),
        )
        .expect("a host route"),
    );
    let limit = Duration::from_millis(env_count("H135_NEIGHBOUR_LIMIT_MS", 2_000) as u64);
    let rounds = env_count("H135_NEIGHBOUR_ROUNDS", 16) as u64;
    let busy = Busy::start();
    let mut ends: std::collections::BTreeMap<String, usize> = Default::default();
    for round in 0..rounds {
        let held = fixture.counters(100_000 + round * 10)["blocked"]
            .as_u64()
            .unwrap_or(0);
        let call = |name: &'static str, wait: Duration| {
            let host = std::sync::Arc::clone(&host);
            tokio::spawn(async move {
                let mut accounting = ResponseAccounting::default();
                host.complete(
                    &HostExecution::child_session(&format!("h135-{name}-{round}"), 1, 0),
                    ("You answer one question.", "a prompt"),
                    256,
                    tokio::time::Instant::now() + wait,
                    ResponseAllowance::FULL,
                    &mut accounting,
                )
                .await
                .map(|text| format!("an answer of {} bytes", text.text.len()))
                .unwrap_or_else(|failure| format!("{:?} sent={}", failure.error, failure.sent))
            })
        };
        let wait_held = |count: u64, id: u64| {
            let fixture = &fixture;
            async move {
                let began = Instant::now();
                while fixture.counters(id)["blocked"].as_u64().unwrap_or(0) != held + count {
                    assert!(
                        began.elapsed() < Duration::from_secs(20),
                        "a call did not reach the backend"
                    );
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            }
        };
        assert_eq!(
            fixture.control(100_001 + round * 10, "block-next-call")["ok"],
            true
        );
        // The neighbour first, so that its held call is the older one.
        let neighbour = call("neighbour", Duration::from_secs(30));
        wait_held(1, 100_002 + round * 10).await;
        assert_eq!(
            fixture.control(100_003 + round * 10, "block-next-call")["ok"],
            true
        );
        let limited = call("limited", limit);
        wait_held(2, 100_004 + round * 10).await;
        let limited = limited.await.expect("the limited call ends");
        tokio::time::sleep(Duration::from_secs(1)).await;
        // The neighbour's model answers now.
        let released = fixture.control(100_005 + round * 10, "release-blocked-call");
        let neighbour = neighbour.await.expect("the neighbour ends");
        println!(
            "NEIGHBOUR round {round}: the call at its limit is told {limited}; its neighbour, whose model answered one second later (release accepted: {}), is told {neighbour}",
            released["result"]["accepted"]
        );
        *ends
            .entry(format!("limited: {limited}; neighbour: {neighbour}"))
            .or_default() += 1;
    }
    drop(busy);
    fixture.shutdown();
    println!("NEIGHBOUR over {rounds} rounds: {ends:#?}");
    assert!(
        ends.keys()
            .all(|end| end.ends_with("neighbour: an answer of 16 bytes")),
        "a call that met its time limit took its neighbour's answer with it: {ends:#?}"
    );
}

/// Many short calls of the daemon on its one connection, which the first run dials and the last
/// one closes (746a0ff96): `H135_CHURN_CALLS` (240) calls of the review's host route start at
/// staggered instants over `H135_CHURN_WAVES` (6) waves, so that runs begin while others end and
/// the connection is closed and dialed again between them. The model answers each at once. The
/// test prints how the calls ended.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn calls_that_begin_while_others_end_on_the_daemons_one_connection_are_answered() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = std::sync::Arc::new(
        HostExecution::new(
            std::sync::Arc::new(HostFactory {
                connection_file: fixture.connection_file(),
                own: Default::default(),
            }),
            root.path().join("project"),
            "opencode".to_owned(),
            Default::default(),
            "test/model".to_owned(),
        )
        .expect("a host route"),
    );
    let calls = env_count("H135_CHURN_CALLS", 240) as u64;
    let waves = env_count("H135_CHURN_WAVES", 6) as u64;
    // With `H135_CHURN_BUSY=1` the host's processors are busy throughout.
    let _busy = (env_count("H135_CHURN_BUSY", 0) == 1).then(Busy::start);
    let mut ends: std::collections::BTreeMap<String, usize> = Default::default();
    for wave in 0..waves {
        let flight: Vec<_> = (0..calls / waves)
            .map(|index| {
                let host = std::sync::Arc::clone(&host);
                tokio::spawn(async move {
                    // A spread of starts inside 600 ms, so that a few calls stand alone on the connection.
                    tokio::time::sleep(Duration::from_millis((index * 37 + wave * 11) % 600)).await;
                    let mut accounting = ResponseAccounting::default();
                    host.complete(
                        &HostExecution::child_session(&format!("h135-churn-{wave}-{index}"), 1, 0),
                        ("You answer one question.", "a prompt"),
                        256,
                        tokio::time::Instant::now() + Duration::from_secs(20),
                        ResponseAllowance::FULL,
                        &mut accounting,
                    )
                    .await
                    .map(|text| format!("an answer of {} bytes", text.text.len()))
                    .unwrap_or_else(|failure| format!("{:?} sent={}", failure.error, failure.sent))
                })
            })
            .collect();
        for call in flight {
            *ends.entry(call.await.expect("a call ends")).or_default() += 1;
        }
        // The connection stands idle and is closed before the next wave dials it again.
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let counters = fixture.counters(110_000);
    fixture.shutdown();
    println!("CHURN {calls} calls in {waves} waves ended: {ends:#?}; backend counters {counters}");
    assert_eq!(
        ends.len(),
        1,
        "calls on the daemon's one connection ended in more than one way though each model answered at once: {ends:#?}"
    );
}

/// A classify task whose caller leaves beside another classify task on the daemon's one
/// connection (746a0ff96: "a fault of the connection ends each run that is on it", and a run
/// that ends "in the middle of its own close" leaves none of its routes to the others). Task A's
/// model is held and its caller waits; task B's model is held and its caller cancels one second
/// in, which drops B's handler in its wait. Then A's model answers. The fixture's answer is no
/// classify document, so a whole A ends as `failed` with the message of a document that was
/// read and refused; an A that B's drop took with it ends another way. The test prints both
/// receipts over `H135_BESIDE_ROUNDS` (6) rounds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_dropped_classify_task_leaves_its_neighbour_on_the_connection_its_answer() {
    use host_runtime::RequestOptions;
    use tokio_util::sync::CancellationToken;
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = std::sync::Arc::new(fixture.client().await);
    let session = "classify-beside";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let memories = seed_memories(&fixture, &client, route, session, 2).await;
    let generation = module_authority(&client, route, session).await;
    let rounds = env_count("H135_BESIDE_ROUNDS", 6) as u64;
    let mut ends: std::collections::BTreeMap<String, usize> = Default::default();
    for round in 0..rounds {
        let held = fixture.counters(120_000 + round * 10)["blocked"]
            .as_u64()
            .unwrap_or(0);
        let send = |name: &str, cancel: CancellationToken| {
            let client = std::sync::Arc::clone(&client);
            let command = serde_json::to_vec(&json!({
                "method": "memory_classifier.run_task",
                "session_id": session,
                "task": "classify",
                "command_id": format!("beside-{name}-{round}"),
                "authority_generation": generation,
                "payload": {"object_ids": memories, "model_chain": ["test/first"], "timeout_ms": 20_000},
            }))
            .expect("request serializes");
            tokio::spawn(async move {
                client
                    .request(
                        route,
                        command,
                        RequestOptions {
                            timeout: Duration::from_secs(40),
                            cancellation: Some(cancel),
                            ..RequestOptions::default()
                        },
                    )
                    .await
                    .map(|response| String::from_utf8_lossy(&response.body).into_owned())
                    .map_err(|error| error.code().to_owned())
            })
        };
        let wait_held = |count: u64, id: u64| {
            let fixture = &fixture;
            async move {
                let began = Instant::now();
                while fixture.counters(id)["blocked"].as_u64().unwrap_or(0) != held + count {
                    assert!(
                        began.elapsed() < Duration::from_secs(20),
                        "a task's call did not reach the backend"
                    );
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            }
        };
        assert_eq!(
            fixture.control(120_001 + round * 10, "block-next-call")["ok"],
            true
        );
        let a = send("a", CancellationToken::new());
        wait_held(1, 120_002 + round * 10).await;
        assert_eq!(
            fixture.control(120_003 + round * 10, "block-next-call")["ok"],
            true
        );
        let leaves = CancellationToken::new();
        let b = send("b", leaves.clone());
        wait_held(2, 120_004 + round * 10).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
        leaves.cancel();
        let b = b.await.expect("task B's request ends");
        tokio::time::sleep(Duration::from_secs(1)).await;
        // Task A's model answers; the fixture hands the release to the oldest held call.
        let released = fixture.control(120_005 + round * 10, "release-blocked-call");
        let a = a.await.expect("task A's request ends");
        let receipt = store_rows(
            root.path(),
            &format!("SELECT state || ' ' || COALESCE(terminal_kind,'(none)') || ' ' || COALESCE(result_json,'(none)') FROM memory_classifier_receipts WHERE command_id = 'beside-a-{round}'"),
        )
        .join(";");
        println!(
            "BESIDE round {round}: B's caller is told {b:?}; A's caller is told {a:?} (release accepted: {}); A's receipt: {receipt}",
            released["result"]["accepted"]
        );
        *ends.entry(receipt).or_default() += 1;
        // B's held call stays at the backend (the fault of the classify finding); free it for the next round.
        fixture.control(120_006 + round * 10, "release-blocked-call");
    }
    drop(client);
    fixture.shutdown();
    println!("BESIDE task A's receipts over {rounds} rounds: {ends:#?}");
    assert!(
        ends.keys()
            .all(|receipt| receipt.contains("classify producer returned")),
        "task A did not end by the reading of its model's answer: {ends:#?}"
    );
}
