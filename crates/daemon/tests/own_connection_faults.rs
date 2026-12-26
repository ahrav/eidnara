//! A fault of the daemon's one connection to its own host while several kinds of run are held on
//! it at the backend: a block-order judging run, a `memory_classifier.run_task`, and the session
//! review's request. Each test starts the direct-host fixture's daemon process on a data root of
//! its own, on the real clock, holds the runs at the fixture's backend, faults the connection, and
//! prints what each caller recorded beside the backend's counters.
//!
//! Written by the outside seat h139 (`outside-attack-faults`) at `ab39af4d8`. The helpers down to
//! `reviewed_session`, and `HostFactory`, are those of the seat h135's `model_wait_faults.rs` (branch
//! `eid-outside/eid-1/outside-h135-faults` at `2185e3a98`), taken as they stand there.
#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, TargetKind};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, request_json, wait_for_store};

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
            "context_store_uuid": "h139-own-connection",
            "project": "h139-own-connection",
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
        "kind": "transform", "boundary": null, "base_revision": "h139-review-1", "session_id": session,
        "serializer_profile": "pi", "render_config": "h139-review", "native_messages": rows,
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

/// The threads of process `pid` that carry the name of a ring client's bridge (`host-ring-client`,
/// which the kernel cuts to fifteen bytes). The daemon's own connection is the one client that
/// runs inside the daemon's process, so each such thread is a bridge of that connection.
fn bridge_threads(pid: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
        return found;
    };
    for task in tasks.flatten() {
        let name = std::fs::read_to_string(task.path().join("comm")).unwrap_or_default();
        if name.trim() == "host-ring-clien"
            && let Some(thread) = task.file_name().to_str().and_then(|id| id.parse().ok())
        {
            found.push(thread);
        }
    }
    found.sort_unstable();
    found
}

/// Sends `signal` to the fixture's process, which this test started.
fn signal(fixture: &FixtureProcess, signal: &str) {
    let status = std::process::Command::new("kill")
        .args([signal, &fixture.pid().to_string()])
        .status()
        .expect("kill runs");
    assert!(status.success(), "kill {signal} failed");
}

/// The lines of the fixture's standard error from line `from` on.
fn log_lines(root: &Path, from: usize) -> Vec<String> {
    std::fs::read_to_string(root.join("fixture-stderr.log"))
        .unwrap_or_default()
        .lines()
        .skip(from)
        .map(str::to_owned)
        .collect()
}

/// The backend's counters, as one line.
fn counters_line(fixture: &FixtureProcess, id: u64) -> String {
    fixture.counters(id).to_string()
}

/// Waits until the backend holds `blocked` calls, 20 seconds at most.
async fn wait_blocked(fixture: &FixtureProcess, id: u64, blocked: u64, what: &str) {
    let began = Instant::now();
    loop {
        let counters = fixture.counters(id);
        if counters["blocked"] == blocked {
            return;
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "{what}: the backend does not hold {blocked} calls: {counters}; log: {:#?}",
            log_lines(fixture.root(), 0)
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Three runs of the daemon held at the backend, each over the daemon's one connection to its
/// own host.
struct Held {
    fixture: Arc<FixtureProcess>,
    client: Arc<Client>,
    route: ClientRoute,
    /// The backend's `started` count once the three were held.
    started_held: u64,
    /// The lines of the daemon's log once the three were held.
    log_held: usize,
    /// The generation of the route's MODULE authority over memories.
    generation: u64,
    /// The caller of `memory_classifier.run_task`.
    classify: tokio::task::JoinHandle<Result<String, String>>,
    /// The caller of the fixture's `review-drain`, which runs the session review's pass.
    review: tokio::task::JoinHandle<Value>,
    held_at: Instant,
}

const SESSION: &str = "own-connection";
/// The budget of the classify task, which its caller outwaits.
const CLASSIFY_BUDGET_MS: u64 = 150_000;

/// Starts a daemon with one reviewed session and holds three runs of it at the backend: the
/// session review's request, a block-order judging run, and a classify task. Each is held by one
/// `block-next-call` of the fixture's backend, taken in that order.
async fn hold_three(root: &Path, label: &str) -> Held {
    let (fixture, client, route) = reviewed_session_with(
        root,
        SESSION,
        r#"{ "history_summarizer": { "model": "test/model" }, "memory_reviewer": { "enabled": true } }"#,
    )
    .await;
    let fixture = Arc::new(fixture);
    let client = Arc::new(client);
    // The drained capture queue began a judging run; its one call ends before a hold is set.
    let settle = Instant::now();
    while settle.elapsed() < Duration::from_secs(20)
        && (fixture.counters(8_190)["started"] == 0
            || live(&fixture, 8_191, "block-order-judging-live"))
    {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let before = fixture.counters(8_200);
    let blocked_before = before["blocked"].as_u64().expect("a count");
    println!(
        "{label} before the holds: backend {before}; bridge threads {:?}",
        bridge_threads(fixture.pid())
    );

    // The session review's request.
    assert_eq!(fixture.control(8_201, "block-next-call")["ok"], true);
    let drains = Arc::clone(&fixture);
    let review = tokio::task::spawn_blocking(move || {
        control_within(&drains, 8_202, "review-drain", Duration::from_secs(400))
    });
    wait_blocked(&fixture, 8_203, blocked_before + 1, "the review's request").await;

    // A judging run: one more lasting memory, and a drain that begins its judging.
    seed_memories(&fixture, &client, route, SESSION, 1).await;
    assert_eq!(fixture.control(8_204, "block-next-call")["ok"], true);
    let drain =
        json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});
    let reply = request_json(&client, route, drain).await;
    println!("{label} the drain that begins the judging answers {reply}");
    wait_blocked(&fixture, 8_205, blocked_before + 2, "the judging run").await;
    assert!(live(&fixture, 8_206, "block-order-judging-live"));

    // A classify task whose caller outwaits its budget.
    let memories = vec![format!("mem_{:032x}", 0x0a0a_0a0a_u64)];
    let generation = module_authority(&client, route, SESSION).await;
    assert_eq!(fixture.control(8_207, "block-next-call")["ok"], true);
    let caller = Arc::clone(&client);
    let classify = tokio::spawn(async move {
        let body = json!({
            "method": "memory_classifier.run_task",
            "session_id": SESSION,
            "task": "classify",
            "command_id": "held-1",
            "authority_generation": generation,
            "payload": {"object_ids": memories, "model_chain": ["test/first"], "timeout_ms": CLASSIFY_BUDGET_MS},
        });
        caller
            .request(
                route,
                serde_json::to_vec(&body).expect("request serializes"),
                host_runtime::RequestOptions {
                    timeout: Duration::from_millis(CLASSIFY_BUDGET_MS + 60_000),
                    ..host_runtime::RequestOptions::default()
                },
            )
            .await
            .map(|response| String::from_utf8_lossy(&response.body).into_owned())
            .map_err(|error| format!("{} ({})", error.code(), error.message()))
    });
    wait_blocked(&fixture, 8_208, blocked_before + 3, "the classify task").await;

    let held = fixture.counters(8_209);
    let log_held = log_lines(root, 0).len();
    println!(
        "{label} three runs are held: backend {held}; bridge threads of the daemon {:?}",
        bridge_threads(fixture.pid())
    );
    Held {
        started_held: held["started"].as_u64().expect("a count"),
        fixture,
        client,
        route,
        generation,
        log_held,
        classify,
        review,
        held_at: Instant::now(),
    }
}

/// What the three callers recorded behind a fault.
struct Seen {
    /// What the classify task's caller was answered, where it was answered inside the wait.
    classify: Option<Result<String, String>>,
    /// The classify attempts of the ledger: model, terminal kind, whether a run handle stands.
    attempts: Vec<String>,
    /// The classes the daemon's log names for judging runs that ended behind the holds.
    judging: Vec<String>,
    /// Whether the judging run still holds the project's slot at the end of the wait.
    judging_live: bool,
    /// The lines of the daemon's log behind the holds that name the review.
    review: Vec<String>,
    /// What the fixture's `review-drain` answered, where it answered inside the wait.
    review_drain: Option<Value>,
    /// Model calls the backend began behind the holds.
    began_behind: u64,
    /// The backend's counters at the end of the wait.
    counters: Value,
}

/// The daemon behind the watched runs, for what a test does next.
struct Behind {
    fixture: Arc<FixtureProcess>,
    client: Arc<Client>,
    route: ClientRoute,
    generation: u64,
    /// Whether the caller of `review-drain` still waits on the control socket.
    drain_open: bool,
}

impl Behind {
    fn end(self) {
        drop(self.client);
        if self.drain_open {
            // The drain's caller still reads the control socket; ending the daemon ends its read.
            signal(&self.fixture, "-KILL");
        }
        if let Some(fixture) = Arc::into_inner(self.fixture) {
            fixture.shutdown();
        }
    }
}

/// Watches the three held runs for `wait` at the most, prints when each ends, and reads what
/// each caller recorded.
async fn observe(held: Held, label: &str, wait: Duration) -> (Seen, Behind) {
    let Held {
        fixture,
        client,
        route,
        generation,
        started_held,
        log_held,
        classify,
        review,
        held_at,
    } = held;
    let root = fixture.root().to_path_buf();
    let began = Instant::now();
    let (mut classify_done, mut review_done, mut judging_done) = (false, false, false);
    let mut id = 20_000;
    while began.elapsed() < wait && !(classify_done && review_done && judging_done) {
        id += 1;
        if !classify_done && classify.is_finished() {
            classify_done = true;
            println!(
                "{label} at {:?}: the classify task's caller is answered",
                held_at.elapsed()
            );
        }
        if !review_done && review.is_finished() {
            review_done = true;
            println!(
                "{label} at {:?}: the review's drain is answered",
                held_at.elapsed()
            );
        }
        if !judging_done && !live(&fixture, id, "block-order-judging-live") {
            judging_done = true;
            println!(
                "{label} at {:?}: the judging run left its slot",
                held_at.elapsed()
            );
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let classify = if classify_done {
        Some(classify.await.expect("the classify caller's task"))
    } else {
        classify.abort();
        None
    };
    let review_drain = if review_done {
        Some(review.await.expect("the drain's task"))
    } else {
        None
    };
    let lines = log_lines(&root, log_held);
    let judging: Vec<String> = lines
        .iter()
        .filter(|line| line.contains("block order judging"))
        .cloned()
        .collect();
    let review: Vec<String> = lines
        .iter()
        .filter(|line| line.contains("memory_reviewer"))
        .cloned()
        .collect();
    let attempts = store_rows(
        &root,
        "SELECT model, terminal_kind, run_handle IS NOT NULL FROM memory_classifier_attempts ORDER BY rowid",
    );
    let counters = fixture.counters(29_000);
    let seen = Seen {
        classify,
        attempts,
        judging,
        judging_live: !judging_done,
        review,
        review_drain,
        began_behind: counters["started"].as_u64().unwrap_or(0) - started_held,
        counters,
    };
    println!("{label} classify caller: {:?}", seen.classify);
    println!(
        "{label} classify attempts (model|terminal|handle): {:?}",
        seen.attempts
    );
    println!(
        "{label} judging still live: {}; log: {:#?}",
        seen.judging_live, seen.judging
    );
    println!(
        "{label} review drain: {:?}; log: {:#?}",
        seen.review_drain, seen.review
    );
    println!(
        "{label} backend {} ; model calls begun behind the holds: {}; bridge threads {:?}",
        seen.counters,
        seen.began_behind,
        bridge_threads(fixture.pid())
    );
    for line in lines
        .iter()
        .filter(|line| !line.contains("block order judging") && !line.contains("memory_reviewer"))
    {
        println!("{label} log: {line}");
    }
    match client.host_status().await {
        Ok(status) => println!(
            "{label} host status: health {:?}; model execution {}",
            status.health,
            status.metrics["components"]["model_execution"]
                .to_string()
                .chars()
                .take(900)
                .collect::<String>()
        ),
        Err(error) => println!(
            "{label} host status: {} ({})",
            error.code(),
            error.message()
        ),
    }
    let drain_open = seen.review_drain.is_none();
    (
        seen,
        Behind {
            fixture,
            client,
            route,
            generation,
            drain_open,
        },
    )
}

/// Frees the three held calls, in the order they were held.
fn release_three(fixture: &FixtureProcess, id: u64) {
    for index in 0..3 {
        let released = fixture.control(id + index, "release-blocked-call");
        assert_eq!(released["ok"], true, "{released}");
    }
}

/// The control: the three runs are held for two seconds and freed, with no fault of the
/// connection. Each caller has its answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn three_held_runs_that_are_freed_have_their_answers() {
    let root = tempfile::tempdir().expect("fixture state root");
    let held = hold_three(root.path(), "CONTROL").await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    release_three(&held.fixture, 30_000);
    let (seen, behind) = observe(held, "CONTROL", Duration::from_secs(60)).await;
    behind.end();
    assert_eq!(
        seen.began_behind, 0,
        "no call is begun again: {}",
        seen.counters
    );
    assert!(!seen.judging_live, "the judging run ends");
    // The fixture's backend answers each call with a text that is no reply of a judging run or of
    // a classify task, so an answered call reads as `reply_unreadable` and as a `complete` attempt.
    assert_eq!(seen.attempts, ["test/first|complete|1"]);
    assert_eq!(
        seen.judging,
        ["daemon: block order judging ended: reply_unreadable"]
    );
}

/// Ends the bridge of the daemon's own connection from outside: `strace` answers the bridge
/// thread's wait with "nothing ready" and its next look at the setup socket with "end of file",
/// which is what the bridge reads where the host has closed the connection. The bridge then
/// says goodbye and closes, as it does behind a host that left. Returns `strace`'s record.
fn cut_the_bridge(fixture: &FixtureProcess, record: &Path) -> String {
    cut_the_bridge_of(fixture.pid(), record)
}

/// [`cut_the_bridge`] for the one bridge thread of process `pid`.
fn cut_the_bridge_of(pid: u32, record: &Path) -> String {
    let threads = bridge_threads(pid);
    assert_eq!(
        threads.len(),
        1,
        "one bridge of the daemon's own connection: {threads:?}"
    );
    let mut strace = std::process::Command::new("strace")
        .args(["-p", &threads[0].to_string(), "-o"])
        .arg(record)
        .args([
            "-e",
            "trace=poll,ppoll,restart_syscall,recvfrom",
            "-e",
            "inject=poll,ppoll,restart_syscall:retval=0",
            "-e",
            "inject=recvfrom:retval=0",
        ])
        .stdin(std::process::Stdio::null())
        .spawn()
        .expect("strace starts");
    // The one thread it traces ends with the bridge, and strace with it.
    let began = Instant::now();
    loop {
        if strace.try_wait().expect("strace's status").is_some() {
            break;
        }
        if began.elapsed() > Duration::from_secs(15) {
            let _ = strace.kill();
            let _ = strace.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    std::fs::read_to_string(record).unwrap_or_default()
}

/// The connection is cut under the three held runs. Each run ends at once: the daemon's log names
/// a failed judging run, the ledger a failed classify attempt, and the review a request that
/// ended without an answer. A run that ends asks the host to end its model call (each of the
/// three deletes its session; a fold cancels its run). The test prints what
/// each caller recorded, what the host holds of the three calls ten seconds behind the cut, and
/// what a classify task that begins behind the cut meets.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cut_of_the_daemons_connection_under_three_held_runs() {
    let root = tempfile::tempdir().expect("fixture state root");
    let held = hold_three(root.path(), "CUT").await;
    let record = cut_the_bridge(&held.fixture, &root.path().join("strace-cut.txt"));
    for line in record.lines().take(12) {
        println!("CUT strace: {line}");
    }
    println!(
        "CUT at {:?}: the bridge is cut; bridge threads {:?}; backend {}",
        held.held_at.elapsed(),
        bridge_threads(held.fixture.pid()),
        counters_line(&held.fixture, 30_100)
    );
    tokio::time::sleep(Duration::from_secs(2)).await;
    println!(
        "CUT two seconds behind the cut: bridge threads {:?}; backend {}",
        bridge_threads(held.fixture.pid()),
        counters_line(&held.fixture, 30_101)
    );
    let (seen, behind) = observe(held, "CUT", Duration::from_secs(240)).await;
    println!(
        "CUT model calls begun behind the cut: {}",
        seen.began_behind
    );
    // What the host still holds of the three calls, and what a run that begins behind the cut meets.
    tokio::time::sleep(Duration::from_secs(8)).await;
    let ten = behind.fixture.counters(30_102);
    let held_on = ten["blocked"].as_u64().unwrap_or(0)
        - ten["cancelled"].as_u64().unwrap_or(0)
        - ten["released"].as_u64().unwrap_or(0);
    println!(
        "CUT ten seconds behind the cut: backend {ten}; model calls of the ended runs that the host still runs: {held_on}"
    );
    let again = classify_once(&behind, "behind-the-cut", 20_000).await;
    println!(
        "CUT a classify task begun behind the cut: caller {again:?}; attempts {:?}; backend {}; bridge threads {:?}",
        store_rows(
            behind.fixture.root(),
            "SELECT operation_key, attempt_index, model, terminal_kind, session_released_at_ms IS NOT NULL FROM memory_classifier_attempts ORDER BY rowid"
        ),
        counters_line(&behind.fixture, 30_103),
        bridge_threads(behind.fixture.pid())
    );
    release_three(&behind.fixture, 30_110);
    tokio::time::sleep(Duration::from_secs(3)).await;
    println!(
        "CUT the three held calls freed: backend {}; attempts {:?}",
        counters_line(&behind.fixture, 30_120),
        store_rows(
            behind.fixture.root(),
            "SELECT operation_key, attempt_index, model, terminal_kind, session_released_at_ms IS NOT NULL FROM memory_classifier_attempts ORDER BY rowid"
        )
    );
    for line in log_lines(behind.fixture.root(), 0)
        .iter()
        .rev()
        .take(6)
        .rev()
    {
        println!("CUT log tail: {line}");
    }
    behind.end();
    assert_eq!(
        held_on, 0,
        "ten seconds behind the cut the host still runs the model calls of {held_on} runs that the daemon ended: {ten}"
    );
    assert!(
        !seen
            .judging
            .iter()
            .any(|line| line.ends_with("session_not_deleted")),
        "behind the cut the judging run leaves its session, with the prompt, at the host: {:?}",
        seen.judging
    );
}

/// One `memory_classifier.run_task` under `command`, with a budget of `budget_ms`, waited out.
async fn classify_once(behind: &Behind, command: &str, budget_ms: u64) -> Result<String, String> {
    let generation = behind.generation;
    let body = json!({
        "method": "memory_classifier.run_task",
        "session_id": SESSION,
        "task": "classify",
        "command_id": command,
        "authority_generation": generation,
        "payload": {"object_ids": [format!("mem_{:032x}", 0x0a0a_0a0a_u64)], "model_chain": ["test/first"], "timeout_ms": budget_ms},
    });
    behind
        .client
        .request(
            behind.route,
            serde_json::to_vec(&body).expect("request serializes"),
            host_runtime::RequestOptions {
                timeout: Duration::from_millis(budget_ms + 20_000),
                ..host_runtime::RequestOptions::default()
            },
        )
        .await
        .map(|response| String::from_utf8_lossy(&response.body).into_owned())
        .map_err(|error| format!("{} ({})", error.code(), error.message()))
}

/// The daemon's process is stopped under the three held runs for `H139_STOP_S` seconds (5) and
/// continued, as job control, a frozen control group or a paused machine stops it. Both ends of
/// the daemon's own connection stand still for that time. The three calls are freed one second
/// behind the continue. The test prints what each caller recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_of_the_daemon_under_three_held_runs() {
    let stop = Duration::from_secs(env_count("H139_STOP_S", 5) as u64);
    let label = format!("STOP-{}", stop.as_secs());
    let root = tempfile::tempdir().expect("fixture state root");
    let held = hold_three(root.path(), &label).await;
    signal(&held.fixture, "-STOP");
    tokio::time::sleep(stop).await;
    signal(&held.fixture, "-CONT");
    println!(
        "{label} at {:?}: the daemon is continued; bridge threads {:?}",
        held.held_at.elapsed(),
        bridge_threads(held.fixture.pid())
    );
    tokio::time::sleep(Duration::from_secs(1)).await;
    println!(
        "{label} one second behind the continue: backend {}; bridge threads {:?}",
        counters_line(&held.fixture, 30_200),
        bridge_threads(held.fixture.pid())
    );
    release_three(&held.fixture, 30_210);
    let (seen, behind) = observe(held, &label, Duration::from_secs(240)).await;
    behind.end();
    assert_eq!(
        seen.attempts,
        ["test/first|complete|1"],
        "a stop of {stop:?}, inside each run's wait, leaves the classify task its answer"
    );
    assert_eq!(
        seen.judging,
        ["daemon: block order judging ended: reply_unreadable"],
        "a stop of {stop:?}, inside each run's wait, leaves the judging run its answer"
    );
    assert_eq!(
        seen.began_behind, 0,
        "no call is begun again: {}",
        seen.counters
    );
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

/// Starts `strace` on the one bridge thread of process `pid` so that the thread's `look`-th look
/// at its setup socket from now on reads "end of file", as it does where the host has closed the
/// connection. The bridge looks at the socket each time it finds nothing to send and nothing to
/// read, so `look` walks the cut through the pauses of the traffic that follows.
fn cut_at_look(pid: u32, look: usize, record: &Path) -> std::process::Child {
    let threads = bridge_threads(pid);
    assert_eq!(
        threads.len(),
        1,
        "one bridge of the connection: {threads:?}"
    );
    let socket = setup_socket_of(threads[0], &record.with_extension("wait"));
    let child = std::process::Command::new("strace")
        .args(["-p", &threads[0].to_string(), "-o"])
        .arg(record)
        .arg(format!("--trace-fds={socket}"))
        .args(["-e", "trace=recvfrom", "-e"])
        .arg(format!("inject=recvfrom:retval=0:when={look}"))
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("strace starts");
    // strace has the thread once its record stands.
    let began = Instant::now();
    while !record.exists() && began.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(50));
    child
}

/// The descriptor of the setup socket that bridge thread `thread` watches: the one its wait
/// names with the events of a close. `strace` ends the wait once with "nothing ready", which the
/// bridge takes as a wake with nothing to do, and the record of that wait names the descriptors.
fn setup_socket_of(thread: u32, record: &Path) -> u32 {
    let mut strace = std::process::Command::new("strace")
        .args(["-p", &thread.to_string(), "-o"])
        .arg(record)
        .args(["-e", "trace=ppoll", "-e", "inject=ppoll:retval=0:when=1"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("strace starts");
    let began = Instant::now();
    let line = loop {
        let text = std::fs::read_to_string(record).unwrap_or_default();
        if let Some(line) = text.lines().find(|line| line.contains("POLLERR")) {
            break line.to_owned();
        }
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "no wait of the bridge: {text}"
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    let _ = std::process::Command::new("kill")
        .args(["-INT", &strace.id().to_string()])
        .status();
    let _ = strace.wait();
    let watched = line
        .split("events=POLLIN|POLLERR")
        .next()
        .unwrap_or_default();
    let descriptor = watched.rsplit("fd=").next().unwrap_or_default();
    descriptor
        .split(',')
        .next()
        .and_then(|number| number.trim().parse().ok())
        .unwrap_or_else(|| panic!("the setup socket of the wait: {line}"))
}

/// Whether the bridge was cut: `strace` ends with the thread it traced. One that still runs
/// after `wait` is ended here, and the connection was not cut.
fn was_cut(mut strace: std::process::Child, wait: Duration) -> bool {
    let began = Instant::now();
    loop {
        if strace.try_wait().expect("strace's status").is_some() {
            return true;
        }
        if began.elapsed() > wait {
            let _ = std::process::Command::new("kill")
                .args(["-INT", &strace.id().to_string()])
                .status();
            let _ = strace.wait();
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The session review's request (`HostExecution::complete`) over a connection that is cut at each
/// pause of the request's own traffic. The requests run in this process over the daemon's
/// producer and its `OwnConnection`, as the daemon's runs do, against the fixture's host: one
/// request is held at the backend and keeps the connection, and a second one begins, with a model
/// that answers at once, while `strace` waits to cut the bridge at its `look`-th look at the setup
/// socket. For each look the test prints what the second request is told (`sent`), how many model
/// calls the backend began for it, and what the held request is told.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cut_at_each_pause_of_a_review_request() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let looks = env_count("H139_LOOKS", 12);
    let first = env_count("H139_FIRST_LOOK", 1);
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = Arc::new(
        HostExecution::new(
            Arc::new(HostFactory {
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
    let mut told_unsent_but_begun = Vec::new();
    let mut begun_twice = Vec::new();
    for look in first..first + looks {
        let id = 40_000 + 10 * look as u64;
        assert_eq!(fixture.control(id, "block-next-call")["ok"], true);
        let blocked = fixture.counters(id + 1)["blocked"]
            .as_u64()
            .expect("a count");
        let holds = Arc::clone(&host);
        let holder = tokio::spawn(async move {
            let mut accounting = ResponseAccounting::default();
            holds
                .complete(
                    &HostExecution::child_session(&format!("h139-holder-{look}"), 1, 0),
                    ("You answer one question.", "a prompt whose answer is held"),
                    256,
                    tokio::time::Instant::now() + Duration::from_secs(60),
                    ResponseAllowance::FULL,
                    &mut accounting,
                )
                .await
                .map(|text| text.text.len())
                .map_err(|failure| format!("{:?} sent={}", failure.error, failure.sent))
        });
        wait_blocked(&fixture, id + 2, blocked + 1, "the held request").await;
        let before = fixture.counters(id + 3);
        let strace = cut_at_look(
            std::process::id(),
            look,
            &root.path().join(format!("look-{look}.txt")),
        );
        let began = Instant::now();
        let mut accounting = ResponseAccounting::default();
        let probe = host
            .complete(
                &HostExecution::child_session(&format!("h139-probe-{look}"), 1, 0),
                (
                    "You answer one question.",
                    "a prompt that is answered at once",
                ),
                256,
                tokio::time::Instant::now() + Duration::from_secs(20),
                ResponseAllowance::FULL,
                &mut accounting,
            )
            .await;
        let took = began.elapsed();
        let cut = was_cut(strace, Duration::from_millis(300));
        tokio::time::sleep(Duration::from_millis(500)).await;
        let after = fixture.counters(id + 4);
        let begun =
            after["started"].as_u64().unwrap_or(0) - before["started"].as_u64().unwrap_or(0);
        assert_eq!(fixture.control(id + 5, "release-blocked-call")["ok"], true);
        let held = tokio::time::timeout(Duration::from_secs(30), holder).await;
        let (word, sent) = match &probe {
            Ok(text) => (format!("an answer of {} bytes", text.text.len()), None),
            Err(failure) => (
                format!("{:?} sent={}", failure.error, failure.sent),
                Some(failure.sent),
            ),
        };
        println!(
            "REVIEW look {look}: cut={cut}; the request that began is told {word} after {took:?}; model calls begun for it: {begun}; the held request is told {:?}; backend {after}",
            held.map(|joined| joined.expect("the holder's task"))
        );
        if sent == Some(false) && begun > 0 {
            told_unsent_but_begun.push(look);
        }
        if begun > 1 {
            begun_twice.push(look);
        }
    }
    fixture.shutdown();
    assert!(
        told_unsent_but_begun.is_empty(),
        "a request whose model call the backend began is told to the review as unsent, at the looks {told_unsent_but_begun:?}"
    );
    assert!(
        begun_twice.is_empty(),
        "the backend began two model calls for one request, at the looks {begun_twice:?}"
    );
}

/// One `memory_classifier.run_task` of `client` under `command` over a chain of `models`, whose
/// caller waits a minute longer than the task's budget.
async fn run_task(
    client: &Client,
    route: ClientRoute,
    session: &str,
    generation: u64,
    command: String,
    models: &[&str],
    budget_ms: u64,
) -> Result<String, String> {
    let body = json!({
        "method": "memory_classifier.run_task",
        "session_id": session,
        "task": "classify",
        "command_id": command,
        "authority_generation": generation,
        "payload": {"object_ids": [format!("mem_{:032x}", 0x0a0a_0a0a_u64)], "model_chain": models, "timeout_ms": budget_ms},
    });
    client
        .request(
            route,
            serde_json::to_vec(&body).expect("request serializes"),
            host_runtime::RequestOptions {
                timeout: Duration::from_millis(budget_ms + 60_000),
                ..host_runtime::RequestOptions::default()
            },
        )
        .await
        .map(|response| String::from_utf8_lossy(&response.body).into_owned())
        .map_err(|error| format!("{} ({})", error.code(), error.message()))
}

/// A classify task of the daemon over the daemon's own connection, cut at each pause of the
/// task's traffic. One classify task is held at the backend and keeps the connection, and a
/// second one begins, over a chain of two models that answer at once, while `strace` waits to cut
/// the bridge of the daemon's own connection at its `look`-th look at the setup socket. For each
/// look the test prints the attempts the ledger holds for the second task, how many model calls
/// the backend began for it, and what its caller is told.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cut_at_each_pause_of_a_classify_task() {
    let looks = env_count("H139_LOOKS", 12);
    let first = env_count("H139_FIRST_LOOK", 1);
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = Arc::new(fixture.client().await);
    // With `H139_TERMINALS` set, that many terminals have a connection, the test's own among them.
    let mut terminals = Vec::new();
    for _ in 1..env_count("H139_TERMINALS", 1) {
        terminals.push(fixture.client().await);
    }
    let session = "classify-looks";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;
    let generation = module_authority(&client, route, session).await;
    let attempts = |root: &Path| {
        store_rows(
            root,
            "SELECT attempt_index, model, terminal_kind FROM memory_classifier_attempts ORDER BY rowid",
        )
    };
    let mut unsent_but_begun = Vec::new();
    let mut more_calls_than_attempts = Vec::new();
    for look in first..first + looks {
        let id = 50_000 + 10 * look as u64;
        assert_eq!(fixture.control(id, "block-next-call")["ok"], true);
        let blocked = fixture.counters(id + 1)["blocked"]
            .as_u64()
            .expect("a count");
        let holds = Arc::clone(&client);
        let holder = tokio::spawn(async move {
            let command = format!("holder-{look}");
            run_task(
                &holds,
                route,
                session,
                generation,
                command,
                &["test/held"],
                60_000,
            )
            .await
        });
        wait_blocked(&fixture, id + 2, blocked + 1, "the held task").await;
        let rows_before = attempts(root.path()).len();
        let before = fixture.counters(id + 3);
        let strace = cut_at_look(
            fixture.pid(),
            look,
            &root.path().join(format!("look-{look}.txt")),
        );
        let began = Instant::now();
        let command = format!("probe-{look}");
        let models = ["test/first", "test/second"];
        let probe = run_task(
            &client, route, session, generation, command, &models, 20_000,
        )
        .await;
        let took = began.elapsed();
        let cut = was_cut(strace, Duration::from_millis(300));
        tokio::time::sleep(Duration::from_millis(500)).await;
        let after = fixture.counters(id + 4);
        let begun =
            after["started"].as_u64().unwrap_or(0) - before["started"].as_u64().unwrap_or(0);
        let rows: Vec<String> = attempts(root.path()).split_off(rows_before);
        // The receipt of the task that began is the last one written; the held task's stands open.
        let receipt = store_rows(
            root.path(),
            "SELECT state, terminal_kind FROM memory_classifier_receipts WHERE state = 'complete' ORDER BY updated_at_ms DESC LIMIT 1",
        );
        assert_eq!(fixture.control(id + 5, "release-blocked-call")["ok"], true);
        let held = tokio::time::timeout(Duration::from_secs(30), holder).await;
        println!(
            "CLASSIFY look {look}: cut={cut}; attempts of the task that began {rows:?}, its receipt {receipt:?}; model calls begun for it: {begun}; its caller is told {} after {took:?}; the held task's caller is told {}; backend {after}",
            short(&probe),
            match held {
                Ok(joined) => short(&joined.expect("the holder's task")),
                Err(_) => "nothing in 30 s".to_owned(),
            }
        );
        let counted = rows
            .iter()
            .filter(|row| !row.ends_with("|not_sent"))
            .count() as u64;
        if rows.iter().any(|row| row.ends_with("|not_sent")) && begun > counted {
            unsent_but_begun.push(look);
        }
        if begun > rows.len() as u64 {
            more_calls_than_attempts.push(look);
        }
    }
    drop(terminals);
    drop(client);
    fixture.shutdown();
    assert!(
        unsent_but_begun.is_empty(),
        "an attempt whose model call the backend began is recorded as not sent, at the looks {unsent_but_begun:?}"
    );
    assert!(
        more_calls_than_attempts.is_empty(),
        "the backend began more model calls than the ledger holds attempts, at the looks {more_calls_than_attempts:?}"
    );
}

/// The first hundred and sixty bytes of what a caller was told.
fn short(told: &Result<String, String>) -> String {
    let text = match told {
        Ok(body) => format!("ok {body}"),
        Err(error) => format!("error {error}"),
    };
    text.chars().take(160).collect()
}

/// Many requests on the one connection that meet their time limit at one instant, beside a
/// request that has time left. The requests run in this process over the daemon's producer and
/// its `OwnConnection`, as the daemon's runs do, against the fixture's host. One request with a
/// wait of 60 seconds is held at the backend. `H139_BURST` (24) more share one deadline
/// `H139_BURST_LIMIT_MS` (3,000) ahead: seven are held at the backend's other processes, and the
/// others wait in the host's queue. Each of them ends at that instant with its cancel, the
/// deletion of its session and the close of its routes, all over the one connection. Two seconds
/// later the first request's model answers. The test prints how each request ended.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn requests_that_meet_their_limit_at_one_instant_leave_a_neighbour_its_answer() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let burst = env_count("H139_BURST", 24);
    let limit = Duration::from_millis(env_count("H139_BURST_LIMIT_MS", 3_000) as u64);
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = Arc::new(
        HostExecution::new(
            Arc::new(HostFactory {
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
    let request = |host: Arc<HostExecution>, name: String, deadline: tokio::time::Instant| async move {
        let mut accounting = ResponseAccounting::default();
        host.complete(
            &HostExecution::child_session(&name, 1, 0),
            ("You answer one question.", "a prompt whose answer is held"),
            256,
            deadline,
            ResponseAllowance::FULL,
            &mut accounting,
        )
        .await
        .map(|text| text.text.len())
        .map_err(|failure| format!("{:?} sent={}", failure.error, failure.sent))
    };
    assert_eq!(fixture.control(60_000, "block-next-call")["ok"], true);
    let neighbour = tokio::spawn(request(
        Arc::clone(&host),
        "h139-neighbour".to_owned(),
        tokio::time::Instant::now() + Duration::from_secs(60),
    ));
    wait_blocked(&fixture, 60_001, 1, "the neighbour").await;
    let deadline = tokio::time::Instant::now() + limit;
    let mut ending = Vec::new();
    for index in 0..burst {
        if index < 7 {
            assert_eq!(
                fixture.control(60_100 + index as u64, "block-next-call")["ok"],
                true
            );
        }
        ending.push(tokio::spawn(request(
            Arc::clone(&host),
            format!("h139-burst-{index}"),
            deadline,
        )));
        if index < 7 {
            wait_blocked(
                &fixture,
                60_200 + index as u64,
                index as u64 + 2,
                "a held request",
            )
            .await;
        }
    }
    println!(
        "BURST {burst} requests share one deadline; backend {}; bridge threads {:?}",
        counters_line(&fixture, 60_300),
        bridge_threads(std::process::id())
    );
    // A request that waits in the host's queue can reach a backend process once a held call is
    // ended. Each call that begins from here on is held too, so that it shows whether it is ended.
    let rearm = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let rearming = {
        let (rearm, control) = (Arc::clone(&rearm), fixture.control_path());
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            while rearm.load(std::sync::atomic::Ordering::SeqCst) {
                if let Ok(mut stream) = std::os::unix::net::UnixStream::connect(&control) {
                    let _ = stream
                        .write_all(b"{\"id\":1,\"command\":{\"name\":\"block-next-call\"}}\n");
                    let _ = stream.read(&mut [0_u8; 256]);
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        })
    };
    let mut told: std::collections::BTreeMap<String, usize> = Default::default();
    for call in ending {
        let word = match tokio::time::timeout(limit + Duration::from_secs(40), call).await {
            Ok(joined) => format!("{:?}", joined.expect("a request's task")),
            Err(_) => "nothing 40 s behind the deadline".to_owned(),
        };
        *told.entry(word).or_default() += 1;
    }
    println!("BURST the requests that met their limit were told: {told:#?}");
    tokio::time::sleep(Duration::from_secs(
        env_count("H139_BURST_BEHIND_S", 10) as u64
    ))
    .await;
    rearm.store(false, std::sync::atomic::Ordering::SeqCst);
    rearming
        .join()
        .expect("the thread that holds each later call");
    assert_eq!(fixture.control(60_390, "backend-success")["ok"], true);
    let live = bridge_threads(std::process::id());
    println!(
        "BURST ten seconds behind the deadline: backend {}; bridge threads {live:?}",
        counters_line(&fixture, 60_400)
    );
    // The neighbour's call is the first that was held; the others' calls were ended or are freed with it.
    for index in 0..40 {
        let _ = fixture.control(60_500 + index, "release-blocked-call");
    }
    let neighbour = tokio::time::timeout(Duration::from_secs(70), neighbour).await;
    let neighbour = match neighbour {
        Ok(joined) => joined.expect("the neighbour's task"),
        Err(_) => Err("nothing in 70 s".to_owned()),
    };
    println!(
        "BURST the neighbour, whose model answered inside its wait, is told {neighbour:?}; backend {}",
        counters_line(&fixture, 60_600)
    );
    fixture.shutdown();
    assert!(
        neighbour.is_ok(),
        "{burst} requests that met their limit at one instant ended the connection under a request that had 55 seconds left: it is told {neighbour:?}"
    );
}

/// The control of the cut: a run that ends while the connection stands has its model call ended.
/// A classify task's model is held past the task's budget of two seconds; the task ends with its
/// attempt `cancelled`, deletes its session over the daemon's connection, and the host ends the
/// held call.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_run_that_ends_over_a_standing_connection_has_its_model_call_ended() {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "classify-control";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;
    let generation = module_authority(&client, route, session).await;
    assert_eq!(fixture.control(70_000, "block-next-call")["ok"], true);
    let command = "budget-ends".to_owned();
    let told = run_task(
        &client,
        route,
        session,
        generation,
        command,
        &["test/held"],
        2_000,
    )
    .await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let counters = fixture.counters(70_001);
    let attempts = store_rows(
        root.path(),
        "SELECT attempt_index, model, terminal_kind FROM memory_classifier_attempts ORDER BY rowid",
    );
    println!(
        "ENDS the caller is told {}; attempts {attempts:?}; backend {counters}",
        short(&told)
    );
    drop(client);
    fixture.shutdown();
    assert_eq!(attempts, ["0|test/held|cancelled"]);
    assert_eq!(
        counters["cancelled"], 1,
        "the host ends the held call: {counters}"
    );
}

/// What the last finished classify task was answered, as its receipt holds it.
fn last_receipt(root: &Path) -> String {
    store_rows(
        root,
        "SELECT result_json FROM memory_classifier_receipts WHERE state = 'complete' ORDER BY updated_at_ms DESC LIMIT 1",
    )
    .join(" ")
    .chars()
    .take(300)
    .collect()
}

/// The bridge of the daemon's own connection stands still for `H139_STALL_S` (100) seconds under
/// the three held runs, while the rest of the daemon runs on: `strace` holds the bridge thread
/// ahead of its next wait. One second into the stall the three models answer, so each answer lies
/// in the connection's ring unread. A classify task with a budget of twenty seconds begins three
/// seconds into the stall. Once the three runs have ended, a classify task begins every ten
/// seconds until the stall's end, and one more behind it. The test prints what each caller
/// recorded and when.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "two minutes: the bridge stands still for a hundred seconds"]
async fn a_stall_of_the_bridge_under_three_held_runs() {
    let stall = Duration::from_secs(env_count("H139_STALL_S", 100) as u64);
    let label = format!("STALL-{}", stall.as_secs());
    let root = tempfile::tempdir().expect("fixture state root");
    let held = hold_three(root.path(), &label).await;
    let threads = bridge_threads(held.fixture.pid());
    assert_eq!(threads.len(), 1, "one bridge: {threads:?}");
    let mut strace = std::process::Command::new("strace")
        .args(["-p", &threads[0].to_string(), "-o"])
        .arg(root.path().join("strace-stall.txt"))
        .args(["-e", "trace=ppoll", "-e"])
        .arg(format!(
            "inject=ppoll:delay_enter={}:when=1",
            stall.as_micros()
        ))
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("strace starts");
    let stalled_at = Instant::now();
    tokio::time::sleep(Duration::from_secs(1)).await;
    release_three(&held.fixture, 80_000);
    println!(
        "{label} one second into the stall the three models answered: backend {}",
        counters_line(&held.fixture, 80_010)
    );
    let attempts = |root: &Path| {
        store_rows(
            root,
            "SELECT attempt_index, model, terminal_kind FROM memory_classifier_attempts ORDER BY rowid",
        )
    };
    let (client, route, generation) = (Arc::clone(&held.client), held.route, held.generation);
    let budget = Duration::from_secs(20);
    let first = {
        let (label, root) = (label.clone(), root.path().to_path_buf());
        tokio::spawn(async move {
            tokio::time::sleep_until((stalled_at + Duration::from_secs(3)).into()).await;
            let began = Instant::now();
            let command = "into-the-stall-3s".to_owned();
            let models = ["test/first"];
            let told = run_task(
                &client, route, SESSION, generation, command, &models, 20_000,
            )
            .await;
            let took = began.elapsed();
            println!(
                "{label} a classify task with a budget of 20 s, begun 3 s into the stall: caller told {} after {took:?}; attempts {:?}; receipt {}",
                short(&told),
                attempts(&root),
                last_receipt(&root)
            );
            took
        })
    };
    let (_seen, behind) = observe(held, &label, stall).await;
    let first_took = first.await.expect("the first task's caller");
    let mut refused_at_the_dial = Vec::new();
    let mut round = 0;
    while stalled_at.elapsed() + Duration::from_secs(8) < stall {
        round += 1;
        let (at, rows) = (stalled_at.elapsed(), attempts(behind.fixture.root()).len());
        let began = Instant::now();
        let told = classify_once(&behind, &format!("into-the-stall-{round}"), 20_000).await;
        let dialed = attempts(behind.fixture.root()).len() > rows;
        println!(
            "{label} a classify task begun {at:?} into the stall: caller told {} after {:?}; it has an attempt: {dialed}; receipt {}; bridge threads {:?}",
            short(&told),
            began.elapsed(),
            last_receipt(behind.fixture.root()),
            bridge_threads(behind.fixture.pid())
        );
        if !dialed {
            refused_at_the_dial.push(at.as_secs());
        }
        tokio::time::sleep(Duration::from_secs(10).saturating_sub(began.elapsed())).await;
    }
    tokio::time::sleep((stall + Duration::from_secs(3)).saturating_sub(stalled_at.elapsed())).await;
    let _ = std::process::Command::new("kill")
        .args(["-INT", &strace.id().to_string()])
        .status();
    let _ = strace.wait();
    let rows = attempts(behind.fixture.root()).len();
    let after = classify_once(&behind, "behind-the-stall", 20_000).await;
    println!(
        "{label} a classify task begun {:?} behind the stall's begin: caller {}; it has an attempt: {}; backend {}; bridge threads {:?}",
        stalled_at.elapsed(),
        short(&after),
        attempts(behind.fixture.root()).len() > rows,
        counters_line(&behind.fixture, 80_090),
        bridge_threads(behind.fixture.pid())
    );
    behind.end();
    assert!(
        refused_at_the_dial.is_empty(),
        "behind the end of the stalled connection, classify tasks that began {refused_at_the_dial:?} seconds into the stall got no connection: the daemon's one place stays with the connection whose bridge stands still"
    );
    assert!(
        first_took < budget + Duration::from_secs(2),
        "a classify task with a budget of {budget:?} is answered after {first_took:?}"
    );
}

/// Eight requests on one connection that is cut, and a ninth behind them. The requests run in
/// this process over the daemon's producer and its `OwnConnection`, as the daemon's runs do,
/// against the fixture's host, whose model execution runs eight backend processes at once. Eight
/// requests are held at the backend and the connection is cut under them. Two seconds later a
/// ninth request begins, with a wait of `H139_NINTH_WAIT_S` (5) seconds and a model that would
/// answer at once. The test prints what each request is told and what the backend holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn calls_left_behind_a_cut_leave_the_next_request_a_backend_process() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = Arc::new(
        HostExecution::new(
            Arc::new(HostFactory {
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
    let request = |host: Arc<HostExecution>, name: String, wait: Duration| async move {
        let mut accounting = ResponseAccounting::default();
        host.complete(
            &HostExecution::child_session(&name, 1, 0),
            ("You answer one question.", "a prompt for one answer"),
            256,
            tokio::time::Instant::now() + wait,
            ResponseAllowance::FULL,
            &mut accounting,
        )
        .await
        .map(|text| text.text.len())
        .map_err(|failure| format!("{:?} sent={}", failure.error, failure.sent))
    };
    let mut held = Vec::new();
    for index in 0..8_u64 {
        assert_eq!(
            fixture.control(90_000 + index, "block-next-call")["ok"],
            true
        );
        held.push(tokio::spawn(request(
            Arc::clone(&host),
            format!("h139-left-{index}"),
            Duration::from_secs(120),
        )));
        wait_blocked(&fixture, 90_100 + index, index + 1, "a held request").await;
    }
    let record = cut_the_bridge_of(std::process::id(), &root.path().join("strace-cut.txt"));
    println!(
        "LEFT the connection is cut under eight held requests: {}",
        record.lines().nth(1).unwrap_or_default()
    );
    let mut told: std::collections::BTreeMap<String, usize> = Default::default();
    for call in held {
        let word = match tokio::time::timeout(Duration::from_secs(20), call).await {
            Ok(joined) => format!("{:?}", joined.expect("a request's task")),
            Err(_) => "nothing in 20 s".to_owned(),
        };
        *told.entry(word).or_default() += 1;
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    println!(
        "LEFT the eight requests are told {told:?}; two seconds behind the cut: backend {}",
        counters_line(&fixture, 90_200)
    );
    let wait = Duration::from_secs(env_count("H139_NINTH_WAIT_S", 5) as u64);
    let began = Instant::now();
    let ninth = request(Arc::clone(&host), "h139-ninth".to_owned(), wait).await;
    println!(
        "LEFT a ninth request with a wait of {wait:?} is told {ninth:?} after {:?}; backend {}",
        began.elapsed(),
        counters_line(&fixture, 90_201)
    );
    for index in 0..8 {
        let _ = fixture.control(90_300 + index, "release-blocked-call");
    }
    let tenth = request(Arc::clone(&host), "h139-tenth".to_owned(), wait).await;
    println!(
        "LEFT with the eight held calls freed a tenth request is told {tenth:?}; backend {}",
        counters_line(&fixture, 90_400)
    );
    fixture.shutdown();
    assert!(
        ninth.is_ok(),
        "behind a cut under eight requests the host runs their eight model calls on, and a request that begins then finds no backend process inside its wait of {wait:?}: it is told {ninth:?}"
    );
}

/// The descriptors that process `pid` holds.
fn open_files(pid: u32) -> usize {
    std::fs::read_dir(format!("/proc/{pid}/fd")).map_or(0, Iterator::count)
}

/// The dial of the daemon's own connection, failed at one system call. No run is on the
/// connection, so a classify task that begins dials it. While `strace` follows the daemon's
/// threads, the first call of `call` in each thread fails with `error`: the dial's `connect` to
/// the setup socket, the `recvmsg` that takes the rings' descriptors, the `eventfd2` of a
/// doorbell. The test prints what the task's caller is told and what its receipt holds, then
/// ends the tracing and prints what a second task meets, with the descriptors the daemon holds
/// before the fault and behind the second task.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_dial_of_the_daemons_connection_that_fails_at_one_call() {
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = fixture.client().await;
    let session = "dial-faults";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;
    let generation = module_authority(&client, route, session).await;
    let attempts = |root: &Path| {
        store_rows(
            root,
            "SELECT attempt_index, model, terminal_kind FROM memory_classifier_attempts ORDER BY rowid",
        )
    };
    // One task dials and closes the connection first, so that each later count stands behind a first use.
    let command = "warm".to_owned();
    let _ = run_task(
        &client,
        route,
        session,
        generation,
        command,
        &["test/first"],
        20_000,
    )
    .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let mut sticky = Vec::new();
    let mut leaked = Vec::new();
    for (round, (call, error)) in [
        ("connect", "ECONNREFUSED"),
        ("connect", "EMFILE"),
        ("recvmsg", "ECONNRESET"),
        ("recvmsg", "EMFILE"),
        ("eventfd2", "EMFILE"),
        ("sendmsg", "EPIPE"),
    ]
    .into_iter()
    .enumerate()
    {
        let before = open_files(fixture.pid());
        let record = root.path().join(format!("dial-{round}.txt"));
        let mut strace = std::process::Command::new("strace")
            .args(["-f", "-p", &fixture.pid().to_string(), "-o"])
            .arg(&record)
            .args(["-e", &format!("trace={call}"), "-e"])
            .arg(format!("inject={call}:error={error}:when=1"))
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("strace starts");
        let began = Instant::now();
        while !record.exists() && began.elapsed() < Duration::from_secs(5) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        let rows = attempts(root.path()).len();
        let began = Instant::now();
        let command = format!("faulted-{round}");
        let told = run_task(
            &client,
            route,
            session,
            generation,
            command,
            &["test/first"],
            20_000,
        )
        .await;
        let took = began.elapsed();
        let reached = attempts(root.path()).split_off(rows);
        let receipt = last_receipt(root.path());
        let _ = std::process::Command::new("kill")
            .args(["-INT", &strace.id().to_string()])
            .status();
        let _ = strace.wait();
        let injected = std::fs::read_to_string(&record)
            .unwrap_or_default()
            .lines()
            .filter(|line| line.contains("(INJECTED)"))
            .count();
        tokio::time::sleep(Duration::from_millis(1_500)).await;
        let rows = attempts(root.path()).len();
        let command = format!("behind-{round}");
        let again = run_task(
            &client,
            route,
            session,
            generation,
            command,
            &["test/first"],
            20_000,
        )
        .await;
        let recovered = attempts(root.path()).split_off(rows);
        tokio::time::sleep(Duration::from_millis(1_500)).await;
        let after = open_files(fixture.pid());
        println!(
            "DIAL {call} fails with {error} ({injected} calls injected): caller told {} after {took:?}; attempts {reached:?}; receipt {receipt}; a task behind the fault: {} attempts {recovered:?}; descriptors of the daemon {before} -> {after}; bridge threads {:?}",
            short(&told),
            short(&again),
            bridge_threads(fixture.pid())
        );
        if recovered != ["0|test/first|complete"] {
            sticky.push(format!("{call} {error}"));
        }
        if after > before {
            leaked.push(format!("{call} {error}: {before} -> {after}"));
        }
    }
    drop(client);
    fixture.shutdown();
    assert!(
        sticky.is_empty(),
        "a task that begins behind a failed dial does not reach its model: {sticky:?}"
    );
    assert!(
        leaked.is_empty(),
        "a failed dial leaves descriptors with the daemon: {leaked:?}"
    );
}

/// Many requests that are dropped while their routes open, beside a request that has time left.
/// A request that ends inside its route's open leaves the host a route that the client closes
/// once the host has answered the open, with a frame that takes one of the client's places for
/// cleanup; the daemon's connection counts four such places for all its runs
/// (`ROUTES_CLOSED_AT_ONCE`, `crates/daemon/src/history_summarizer_producer.rs`), and a frame that
/// finds none ends the connection under every run. The requests run in this process over the
/// daemon's producer and its `OwnConnection`, against the fixture's host. One request with a wait
/// of 120 seconds is held at the backend. Each of `H139_OPEN_ROUNDS` (40) rounds begins
/// `H139_OPEN_BURST` (48) requests at once, with one deadline that lies some hundred microseconds
/// ahead and moves on by `H139_OPEN_STEP_US` (100) from round to round. The test prints how the
/// requests of each round ended and whether the connection still stands, and at the end what
/// the first request is told.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn requests_dropped_while_their_routes_open_leave_a_neighbour_its_answer() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let rounds = env_count("H139_OPEN_ROUNDS", 40);
    let burst = env_count("H139_OPEN_BURST", 48);
    let step = Duration::from_micros(env_count("H139_OPEN_STEP_US", 100) as u64);
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let host = Arc::new(
        HostExecution::new(
            Arc::new(HostFactory {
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
    let request = |host: Arc<HostExecution>, name: String, deadline: tokio::time::Instant| async move {
        let mut accounting = ResponseAccounting::default();
        host.complete(
            &HostExecution::child_session(&name, 1, 0),
            ("You answer one question.", "a prompt for one answer"),
            256,
            deadline,
            ResponseAllowance::FULL,
            &mut accounting,
        )
        .await
        .map(|text| text.text.len())
        .map_err(|failure| format!("{:?} sent={}", failure.error, failure.sent))
    };
    assert_eq!(fixture.control(95_000, "block-next-call")["ok"], true);
    let neighbour = tokio::spawn(request(
        Arc::clone(&host),
        "h139-open-neighbour".to_owned(),
        tokio::time::Instant::now() + Duration::from_secs(120),
    ));
    wait_blocked(&fixture, 95_001, 1, "the neighbour").await;
    let stands = bridge_threads(std::process::id());
    assert_eq!(stands.len(), 1, "one bridge: {stands:?}");
    let mut ended_in = None;
    for round in 0..rounds {
        let wait = step * (round as u32 + 1);
        let deadline = tokio::time::Instant::now() + wait;
        let calls: Vec<_> = (0..burst)
            .map(|index| {
                tokio::spawn(request(
                    Arc::clone(&host),
                    format!("h139-open-{round}-{index}"),
                    deadline,
                ))
            })
            .collect();
        let mut told: std::collections::BTreeMap<String, usize> = Default::default();
        for call in calls {
            let word = match tokio::time::timeout(Duration::from_secs(40), call).await {
                Ok(joined) => format!("{:?}", joined.expect("a request's task")),
                Err(_) => "nothing in 40 s".to_owned(),
            };
            *told.entry(word).or_default() += 1;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        let now = bridge_threads(std::process::id());
        println!(
            "OPEN round {round}: {burst} requests with a wait of {wait:?} are told {told:?}; bridge threads {now:?}; backend {}",
            counters_line(&fixture, 95_100 + round as u64)
        );
        if now != stands && ended_in.is_none() {
            ended_in = Some(round);
            break;
        }
    }
    for index in 0..40 {
        let _ = fixture.control(95_500 + index, "release-blocked-call");
    }
    let neighbour = match tokio::time::timeout(Duration::from_secs(30), neighbour).await {
        Ok(joined) => joined.expect("the neighbour's task"),
        Err(_) => Err("nothing in 30 s".to_owned()),
    };
    println!(
        "OPEN the neighbour is told {neighbour:?}; the connection ended in round {ended_in:?}; backend {}",
        counters_line(&fixture, 95_600)
    );
    fixture.shutdown();
    assert!(
        neighbour.is_ok(),
        "requests that were dropped while their routes opened ended the connection under a request that had time left (round {ended_in:?}): it is told {neighbour:?}"
    );
}

/// The daemon's runs one behind the other while sixteen terminals have their connections: each
/// run that finds no connection standing dials the daemon's own, right behind the close of the
/// run before it. `H139_CHURN_TASKS` (96) classify tasks run one behind the other, and then
/// tasks begin every 40 to 70 milliseconds, eight for each of eleven periods, so that a task begins around
/// the end of the one before it. A project has 200 classify attempts a day, and the test stays
/// under them. The test prints how many reached their model and what the
/// others were told.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn runs_one_behind_the_other_beside_sixteen_terminals_get_the_connection() {
    let tasks = env_count("H139_CHURN_TASKS", 96);
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = Arc::new(fixture.client().await);
    let session = "churn-beside-sixteen";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;
    let generation = module_authority(&client, route, session).await;
    let mut terminals = Vec::new();
    for _ in 0..15 {
        terminals.push(fixture.client().await);
    }
    let seventeenth = Client::connect(fixture.connection_file()).await;
    println!(
        "CHURN sixteen terminals stand; a seventeenth is told {}",
        match &seventeenth {
            Ok(_) => "a connection".to_owned(),
            Err(error) => format!("{error}"),
        }
    );
    drop(seventeenth);
    let attempts = |root: &Path| {
        store_rows(
            root,
            "SELECT COUNT(*) FROM memory_classifier_attempts WHERE terminal_kind = 'complete'",
        )
        .join("")
        .parse::<usize>()
        .unwrap_or(0)
    };
    let refused_receipts = |root: &Path| {
        store_rows(
            root,
            "SELECT result_json FROM memory_classifier_receipts WHERE result_json LIKE '%host client%' ORDER BY updated_at_ms",
        )
    };
    let began = Instant::now();
    for index in 0..tasks {
        let command = format!("behind-{index}");
        let _ = run_task(
            &client,
            route,
            session,
            generation,
            command,
            &["test/first"],
            20_000,
        )
        .await;
    }
    let one_behind_the_other = attempts(root.path());
    println!(
        "CHURN {tasks} tasks one behind the other in {:?}: {one_behind_the_other} reached their model; told otherwise: {:?}",
        began.elapsed(),
        refused_receipts(root.path())
    );
    let mut overlapping = Vec::new();
    let mut begun = 0;
    for period in (40..=70).step_by(3) {
        for index in 0..8 {
            begun += 1;
            let caller = Arc::clone(&client);
            let command = format!("every-{period}-{index}");
            overlapping.push(tokio::spawn(async move {
                run_task(
                    &caller,
                    route,
                    session,
                    generation,
                    command,
                    &["test/first"],
                    20_000,
                )
                .await
            }));
            tokio::time::sleep(Duration::from_millis(period)).await;
        }
    }
    for task in overlapping {
        let _ = task.await;
    }
    let all = attempts(root.path());
    let refused = refused_receipts(root.path());
    println!(
        "CHURN {begun} tasks that began every 40 to 70 ms: {} reached their model; told otherwise: {refused:?}; bridge threads {:?}",
        all - one_behind_the_other,
        bridge_threads(fixture.pid())
    );
    drop(terminals);
    drop(client);
    fixture.shutdown();
    assert_eq!(
        (one_behind_the_other, all - one_behind_the_other),
        (tasks, begun),
        "beside sixteen terminals a run that began behind another one's end got no connection: {refused:?}"
    );
}

/// A classify task on a connection that stands still is answered at its budget. One classify
/// task is held at the backend and keeps the daemon's own connection. `strace` holds the bridge
/// thread of that connection for 45 seconds, and one second later a second task begins with a
/// budget of `H139_BUDGET_S` (10) seconds. Its start ends at the budget; the deletion of its
/// session behind that waits on the connection under the producer's own request budget. The
/// test prints when the caller is answered.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_classify_task_on_a_connection_that_stands_still_is_answered_at_its_budget() {
    let budget = Duration::from_secs(env_count("H139_BUDGET_S", 10) as u64);
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = Arc::new(fixture.client().await);
    let session = "budget-behind-a-stall";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;
    let generation = module_authority(&client, route, session).await;
    assert_eq!(fixture.control(97_000, "block-next-call")["ok"], true);
    let holds = Arc::clone(&client);
    let holder = tokio::spawn(async move {
        let command = "holder".to_owned();
        run_task(
            &holds,
            route,
            session,
            generation,
            command,
            &["test/held"],
            120_000,
        )
        .await
    });
    wait_blocked(&fixture, 97_001, 1, "the held task").await;
    let threads = bridge_threads(fixture.pid());
    assert_eq!(threads.len(), 1, "one bridge: {threads:?}");
    let mut strace = std::process::Command::new("strace")
        .args(["-p", &threads[0].to_string(), "-o"])
        .arg(root.path().join("strace-stall.txt"))
        .args([
            "-e",
            "trace=ppoll",
            "-e",
            "inject=ppoll:delay_enter=45000000:when=1",
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("strace starts");
    tokio::time::sleep(Duration::from_secs(1)).await;
    let began = Instant::now();
    let command = "on-a-still-connection".to_owned();
    let budget_ms = budget.as_millis() as u64;
    let told = run_task(
        &client,
        route,
        session,
        generation,
        command,
        &["test/first"],
        budget_ms,
    )
    .await;
    let took = began.elapsed();
    println!(
        "BUDGET a classify task with a budget of {budget:?} on a connection that stands still: caller told {} after {took:?}; receipt {}",
        short(&told),
        last_receipt(root.path())
    );
    let _ = std::process::Command::new("kill")
        .args(["-INT", &strace.id().to_string()])
        .status();
    let _ = strace.wait();
    let _ = fixture.control(97_002, "release-blocked-call");
    let _ = tokio::time::timeout(Duration::from_secs(20), holder).await;
    drop(client);
    fixture.shutdown();
    assert!(
        took < budget + Duration::from_secs(2),
        "a classify task with a budget of {budget:?} is answered after {took:?}: the deletion of its session waited on the connection outside the budget"
    );
}

/// The daemon's process stopped for `H139_SHORT_STOP_MS` (3,000) milliseconds again and again
/// while classify tasks run one behind the other, so that a stop falls into a task's dial, its
/// route's open, its send, its wait or its close. The stop is longer than the two seconds a run
/// waits for its connection and than the host's stall bound. The test prints, for each task that
/// did not reach its model, what its caller was told and how long it took, and the count of the
/// others.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stops_of_the_daemon_under_runs_one_behind_the_other() {
    let tasks = env_count("H139_STOP_TASKS", 150);
    let stop = Duration::from_millis(env_count("H139_SHORT_STOP_MS", 3_000) as u64);
    // Each task's budget, `H139_STOP_BUDGET_MS` (20,000) milliseconds.
    let budget_ms = env_count("H139_STOP_BUDGET_MS", 20_000) as u64;
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = Arc::new(FixtureProcess::start_folding_at(root.path().to_path_buf()));
    let client = Arc::new(fixture.client().await);
    let session = "stops-under-runs";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    seed_memories(&fixture, &client, route, session, 1).await;
    let generation = module_authority(&client, route, session).await;
    // With `H139_STOP_HOLDER` set, one classify task is held at the backend through the stops and keeps the
    // connection, so that no later task dials and each stop falls into a task's traffic or its close.
    let holder = (env_count("H139_STOP_HOLDER", 0) > 0).then(|| {
        assert_eq!(fixture.control(98_000, "block-next-call")["ok"], true);
        let holds = Arc::clone(&client);
        tokio::spawn(async move {
            let command = "held-through-the-stops".to_owned();
            run_task(
                &holds,
                route,
                session,
                generation,
                command,
                &["test/held"],
                900_000,
            )
            .await
        })
    });
    if holder.is_some() {
        wait_blocked(&fixture, 98_001, 1, "the held task").await;
    }
    let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let stops = {
        let (running, fixture) = (Arc::clone(&running), Arc::clone(&fixture));
        std::thread::spawn(move || {
            let mut stops = 0_u64;
            while running.load(std::sync::atomic::Ordering::SeqCst) {
                // The gap grows by seven milliseconds a stop, so the stops fall at other moments of a task.
                std::thread::sleep(Duration::from_millis(350 + 7 * stops));
                if !running.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                signal(&fixture, "-STOP");
                std::thread::sleep(stop);
                signal(&fixture, "-CONT");
                stops += 1;
            }
            stops
        })
    };
    let complete = |root: &Path| {
        store_rows(
            root,
            "SELECT COUNT(*) FROM memory_classifier_attempts WHERE terminal_kind = 'complete'",
        )
        .join("")
        .parse::<usize>()
        .unwrap_or(0)
    };
    let mut reached = 0;
    let mut others = Vec::new();
    for index in 0..tasks {
        let before = complete(root.path());
        let began = Instant::now();
        let command = format!("stopped-{index}");
        let told = run_task(
            &client,
            route,
            session,
            generation,
            command,
            &["test/first"],
            budget_ms,
        )
        .await;
        let took = began.elapsed();
        if complete(root.path()) > before {
            reached += 1;
        } else {
            let line = format!(
                "task {index}: caller told {} after {took:?}; receipt {}",
                short(&told),
                last_receipt(root.path())
            );
            println!("STOPS {line}");
            others.push(line);
        }
    }
    running.store(false, std::sync::atomic::Ordering::SeqCst);
    let stops = stops.join().expect("the thread that stops the daemon");
    if let Some(holder) = holder {
        let _ = fixture.control(98_002, "release-blocked-call");
        let told = tokio::time::timeout(Duration::from_secs(30), holder).await;
        println!(
            "STOPS the task that was held through the stops: caller told {:?}; its attempt {:?}; receipts that tell of the connection {:?}",
            told.map(|joined| joined.map(|told| short(&told))),
            store_rows(
                root.path(),
                "SELECT terminal_kind FROM memory_classifier_attempts WHERE model = 'test/held'"
            ),
            store_rows(
                root.path(),
                "SELECT result_json FROM memory_classifier_receipts WHERE result_json LIKE '%history_summarizer call%'"
            )
        );
    }
    println!(
        "STOPS {stops} stops of {stop:?} under {tasks} tasks: {reached} reached their model, {} did not; attempts by terminal {:?}; backend {}",
        others.len(),
        store_rows(
            root.path(),
            "SELECT terminal_kind, COUNT(*) FROM memory_classifier_attempts GROUP BY terminal_kind"
        ),
        counters_line(&fixture, 98_900)
    );
    drop(client);
    if let Some(fixture) = Arc::into_inner(fixture) {
        fixture.shutdown();
    }
    assert!(
        others.is_empty(),
        "{} of {tasks} classify tasks did not reach their model across {stops} stops of {stop:?}: {others:#?}",
        others.len()
    );
}

/// The host's process stopped for three seconds again and again while review requests run one
/// behind the other, each dialing the connection anew. The requests run in this process over the
/// daemon's producer and its `OwnConnection`, against the fixture's host, so a stop holds the
/// host's end of each dial. The test prints what each request that had no answer is told: a
/// request that ended at its dial has sent nothing, and the review does not count it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stops_of_the_host_under_review_requests_one_behind_the_other() {
    use daemon::memory_reviewer::host_execution::HostExecution;
    use daemon::memory_reviewer::model_request::ResponseAccounting;
    use memory_store::memory_reviewer_ledger::ResponseAllowance;

    let requests = env_count("H139_STOP_REQUESTS", 300);
    let root = tempfile::tempdir().expect("fixture state root");
    let fixture = Arc::new(FixtureProcess::start_folding_at(root.path().to_path_buf()));
    let host = HostExecution::new(
        Arc::new(HostFactory {
            connection_file: fixture.connection_file(),
            own: Default::default(),
        }),
        root.path().join("project"),
        "pi".to_owned(),
        Default::default(),
        "test/model".to_owned(),
    )
    .expect("a host route");
    let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let stops = {
        let (running, fixture) = (Arc::clone(&running), Arc::clone(&fixture));
        std::thread::spawn(move || {
            let mut stops = 0_u64;
            while running.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(150 + 3 * stops));
                if !running.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                signal(&fixture, "-STOP");
                std::thread::sleep(Duration::from_secs(3));
                signal(&fixture, "-CONT");
                stops += 1;
            }
            stops
        })
    };
    let mut told: std::collections::BTreeMap<String, usize> = Default::default();
    for index in 0..requests {
        let mut accounting = ResponseAccounting::default();
        let answered = host
            .complete(
                &HostExecution::child_session(&format!("h139-stopped-{index}"), 1, 0),
                ("You answer one question.", "a prompt for one answer"),
                256,
                tokio::time::Instant::now() + Duration::from_secs(30),
                ResponseAllowance::FULL,
                &mut accounting,
            )
            .await;
        let word = match answered {
            Ok(_) => "an answer".to_owned(),
            Err(failure) => format!("{:?} sent={}", failure.error, failure.sent),
        };
        *told.entry(word).or_default() += 1;
    }
    running.store(false, std::sync::atomic::Ordering::SeqCst);
    let stops = stops.join().expect("the thread that stops the host");
    let counters = fixture.counters(99_000);
    println!(
        "REVIEW-STOPS {stops} stops of 3 s under {requests} requests: told {told:?}; backend {counters}"
    );
    if let Some(fixture) = Arc::into_inner(fixture) {
        fixture.shutdown();
    }
    let sent_unanswered: usize = told
        .iter()
        .filter(|(word, _)| word.ends_with("sent=true"))
        .map(|(_, count)| *count)
        .sum();
    assert_eq!(
        sent_unanswered, 0,
        "requests that met a stop were told as sent and unanswered: {told:?}"
    );
}
