//! A statement the user typed, queued for extraction while the model that extracts it is at fault.
//!
//! The harness runs the extraction model and tells the daemon how each call ended (`memory.capture.submit`). These
//! tests stand in the Pi plugin's place and report what that plugin reports for a fault of the model's endpoint, as
//! the probe of the outside seat h96 read it from the plugin's own executor over pi-ai 1.10.0 (the test
//! `packages/pi-plugin/src/memory-capture-faults.test.ts` holds the same readings):
//!
//! - a stream cut behind its first text, a stream that ends with no stop event, a `200` that carries a proxy's page,
//!   a `400` that names an expired credential, and a stream that stalls behind its headers until the pump's own
//!   bound ends the call: `model_failed`;
//! - an answer cut at the output limit: `output_limit`;
//! - an answer of text that is no document of the extraction contract: the plugin submits it as the output, and the
//!   daemon refuses it as `extraction_failed`;
//! - a call that reaches no provider (refused, closed before any byte, no byte inside the time limit):
//!   `provider_unavailable`.
//!
//! The daemon counts the first three kinds against the source. Each dispatch is counted as well, whatever its end. A
//! model failure of a source's ninth or later dispatch abandons the source: its text is erased and its identity is
//! kept for thirty days, so the same message offered again is not queued again. Three failures pause a source for
//! six hours, and a start of the daemon ends the pause. A statement typed while the endpoint was at fault is then
//! stored by no later call, also once the model answers again.
//!
//! Each test starts the daemon in a child process of its own, because the summarizer chain that reads captured
//! text is set in the user's tier alone, and because the tests step the wall clock past the dispatch backoff.
//! Found by the outside seat `outside-attack-faults` (h96) of the portable memory interface campaign.

#![cfg(unix)]

mod support;

use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle, RouteIdentity};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};

const CHILD: &str = "EIDNARA_TEST_CAPTURE_MODEL_FAULTS_CHILD";
const MODEL: &str = "test/model";
const STATEMENT: &str = "Always run the tests with --locked.";
/// Longer than the longest dispatch backoff, 128 s.
const PAST_THE_BACKOFF_MS: i64 = 129_000;
/// Longer than the pause behind a source's third failure, six hours.
const PAST_THE_PAUSE_MS: i64 = 6 * 60 * 60 * 1000 + 1_000;

/// Whether this process is the parent of the test `name`: it then runs the test in a child whose user tier names
/// the summarizer chain, and fails with the child's output where the child fails.
fn ran_in_a_child(name: &str) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let config_home = tempfile::tempdir().unwrap();
    let config_dir = config_home.path().join("eidnara");
    std::fs::create_dir(&config_dir).unwrap();
    std::fs::write(
        config_dir.join("eidnara.jsonc"),
        format!(r#"{{ "history_summarizer": {{ "model": "{MODEL}" }} }}"#),
    )
    .unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("XDG_CONFIG_HOME", config_home.path())
        .env(CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{stderr}"
    );
    true
}

async fn start(data: Option<tempfile::TempDir>) -> KernelDaemon {
    KernelDaemon::start_with(StartOptions {
        data,
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await
}

/// The user's message as the harness offers it.
fn offer() -> Value {
    json!({"method": "memory.capture", "session_id": SESSION, "messages": [
        {"id": "typed-1", "role": "user", "text": STATEMENT},
    ]})
}

async fn status(daemon: &KernelDaemon) -> Value {
    daemon
        .call(json!({"method": "memory.capture.status", "session_id": SESSION}))
        .await
}

async fn next(daemon: &KernelDaemon) -> Value {
    daemon
        .call(json!({"method": "memory.capture.next", "session_id": SESSION, "model": MODEL}))
        .await
}

/// How one extraction call ends, as the harness tells the daemon.
#[derive(Clone, Copy)]
enum End {
    /// The harness reports the call failed, with one of the contract's words.
    Reported(&'static str),
    /// The harness submits text that is no document of the extraction contract: an answer cut in its middle.
    CutText,
    /// The harness submits a whole answer that names the statement.
    Whole,
}

/// Takes the next extraction work and ends it as `end`. Returns the daemon's two answers.
async fn dispatch(daemon: &KernelDaemon, end: End) -> (Value, Option<Value>) {
    let work = next(daemon).await;
    if work["state"] != "work" {
        return (work, None);
    }
    let mut submit =
        json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"]});
    match end {
        End::Reported(word) => submit["error"] = json!(word),
        End::CutText => {
            submit["model"] = work["model"].clone();
            submit["output"] =
                json!(r#"{"version":1,"decisions":[{"message_id":"m1","memories":[{"categ"#);
        }
        End::Whole => {
            submit["model"] = work["model"].clone();
            submit["output"] = whole_answer(&work);
        }
    }
    let settled = daemon.call(submit).await;
    (work, Some(settled))
}

/// The stored rows of the domain `memory` whose text holds `statement`. The statement's record of the domain
/// `user-statements`, which a capture writes beside its memory, is not counted.
async fn stored_of(daemon: &KernelDaemon, statement: &str) -> usize {
    let read = daemon.read("explicit_search", None, None).await;
    read["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("the read answers rows: {read}"))
        .iter()
        .filter(|row| row["object"]["domain_id"] == "memory" && row.to_string().contains(statement))
        .count()
}

/// The stored memories that hold the first session's statement.
async fn stored(daemon: &KernelDaemon) -> usize {
    stored_of(daemon, STATEMENT).await
}

/// A whole answer for every message of `work`'s prompt, each memory quoting its own message.
fn whole_answer(work: &Value) -> Value {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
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

/// What the queue and the store hold of the statement once the model answers again: the statement is offered, and
/// `faults` end its first dispatches, each behind the backoff of the one before. Every third model failure pauses
/// the source for six hours. With `restarts` a start of the daemon follows it, as a user's restart of a product
/// that does not work does, and a start ends the pause; else the clock passes the pause. Then the model answers
/// whole, the harness offers the same message once more, and the daemon is started once more.
///
/// Returns how many stored memories hold the statement, and the trail of the daemon's answers for a failure.
async fn stored_behind(faults: &[End], restarts: bool) -> (usize, String) {
    let mut daemon = start(None).await;
    let offered = daemon.call(offer()).await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
    let mut trail = String::new();
    let mut failures = 0;
    for (number, end) in faults.iter().enumerate() {
        let (work, settled) = dispatch(&daemon, *end).await;
        trail.push_str(&format!(
            "dispatch {}: next {}, submit {}\n",
            number + 1,
            work["state"],
            settled.map_or_else(|| "none".to_owned(), |settled| settled["state"].to_string()),
        ));
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        if !matches!(end, End::Reported("provider_unavailable" | "cancelled")) {
            failures += 1;
            if failures % 3 == 0 && !restarts {
                kernel::test_clock::step(PAST_THE_PAUSE_MS);
            } else if failures % 3 == 0 {
                daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
            }
        }
    }
    trail.push_str(&format!(
        "status behind the faults: {}\n",
        status(&daemon).await
    ));
    // The model answers again.
    let (work, settled) = dispatch(&daemon, End::Whole).await;
    trail.push_str(&format!(
        "the model answers again: next {}, submit {}\n",
        work["state"],
        settled.map_or_else(|| "none".to_owned(), |settled| settled["state"].to_string()),
    ));
    // The harness offers the same message again, as it does when its transcript is read again.
    let again = daemon.call(offer()).await;
    trail.push_str(&format!("the same message offered again: {again}\n"));
    let (work, _) = dispatch(&daemon, End::Whole).await;
    trail.push_str(&format!("next behind that offer: {}\n", work["state"]));
    let daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
    let (work, _) = dispatch(&daemon, End::Whole).await;
    trail.push_str(&format!("next behind one more start: {}\n", work["state"]));
    trail.push_str(&format!("status at the end: {}\n", status(&daemon).await));
    let count = stored(&daemon).await;
    daemon.shutdown().await;
    (count, trail)
}

/// The control. Nine calls reach no provider, then the model answers: the statement is stored once. A call that
/// reached no provider says nothing of the model's answer, and the daemon counts no failure for it.
#[tokio::test]
async fn nine_calls_that_reach_no_provider_keep_a_typed_statement() {
    if ran_in_a_child("nine_calls_that_reach_no_provider_keep_a_typed_statement") {
        return;
    }
    let (count, trail) = stored_behind(&[End::Reported("provider_unavailable"); 9], true).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
}

/// Nine answers end as the Pi plugin reports a stream cut behind its first text, a stream that stalls behind its
/// headers, a proxy's page and an expired credential: `model_failed`. The model then answers whole.
#[tokio::test]
async fn nine_answers_cut_in_their_stream_keep_a_typed_statement() {
    if ran_in_a_child("nine_answers_cut_in_their_stream_keep_a_typed_statement") {
        return;
    }
    let (count, trail) = stored_behind(&[End::Reported("model_failed"); 9], true).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
}

/// The daemon runs on and is started by nobody: the nine cut answers lie over two pauses of six hours, a little
/// more than twelve hours of a model at fault.
#[tokio::test]
async fn nine_cut_answers_over_twelve_hours_of_one_daemon_keep_a_typed_statement() {
    if ran_in_a_child("nine_cut_answers_over_twelve_hours_of_one_daemon_keep_a_typed_statement") {
        return;
    }
    let (count, trail) = stored_behind(&[End::Reported("model_failed"); 9], false).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
}

/// Nine answers are cut at the output limit, which the plugin reports as `output_limit`.
#[tokio::test]
async fn nine_answers_cut_at_the_output_limit_keep_a_typed_statement() {
    if ran_in_a_child("nine_answers_cut_at_the_output_limit_keep_a_typed_statement") {
        return;
    }
    let (count, trail) = stored_behind(&[End::Reported("output_limit"); 9], true).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
}

/// Nine answers hold the first bytes of a document and no more, which the plugin submits as the output.
#[tokio::test]
async fn nine_answers_of_cut_text_keep_a_typed_statement() {
    if ran_in_a_child("nine_answers_of_cut_text_keep_a_typed_statement") {
        return;
    }
    let (count, trail) = stored_behind(&[End::CutText; 9], true).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
}

/// Eight calls reach no provider, an outage of 255 s of backoff, and the first answer behind them is cut in its
/// stream. No start of the daemon and no pause lies between: one model failure of the ninth dispatch is enough.
#[tokio::test]
async fn an_outage_and_one_cut_answer_keep_a_typed_statement() {
    if ran_in_a_child("an_outage_and_one_cut_answer_keep_a_typed_statement") {
        return;
    }
    let mut faults = [End::Reported("provider_unavailable"); 9];
    faults[8] = End::Reported("model_failed");
    let (count, trail) = stored_behind(&faults, true).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
}

/// No model at the start: with no summarizer chain in the user's tier the statement waits in the queue, across a
/// start of the daemon, and is stored once behind the first answer of a chain that is set later.
#[tokio::test]
async fn a_statement_typed_with_no_model_set_waits_and_is_stored_once_one_is_set() {
    if ran_in_a_child("a_statement_typed_with_no_model_set_waits_and_is_stored_once_one_is_set") {
        return;
    }
    let config = std::path::PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap())
        .join("eidnara")
        .join("eidnara.jsonc");
    let chain = std::fs::read(&config).unwrap();
    std::fs::write(&config, "{}").unwrap();
    let daemon = start(None).await;
    daemon.call(offer()).await;
    let waiting = next(&daemon).await;
    assert_eq!(waiting["state"], "pending", "{waiting}");
    assert_eq!(waiting["pending"], 1, "{waiting}");
    assert_eq!(stored(&daemon).await, 0);
    let data = daemon.shutdown_keeping_data().await;
    std::fs::write(&config, chain).unwrap();
    let daemon = start(Some(data)).await;
    let (work, settled) = dispatch(&daemon, End::Whole).await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(settled.unwrap()["state"], "processed");
    assert_eq!(next(&daemon).await["state"], "ready");
    assert_eq!(stored(&daemon).await, 1);
    daemon.shutdown().await;
}

/// A `session.delete` takes the statement out of the queue while it waits for a model that does not answer: no
/// later answer stores it, in this daemon or behind a start.
#[tokio::test]
async fn a_session_delete_takes_a_waiting_statement_out_of_the_queue() {
    if ran_in_a_child("a_session_delete_takes_a_waiting_statement_out_of_the_queue") {
        return;
    }
    let daemon = start(None).await;
    daemon.call(offer()).await;
    let (work, settled) = dispatch(&daemon, End::Reported("provider_unavailable")).await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(settled.unwrap()["state"], "pending");
    let deleted = daemon
        .call(json!({"method": "session.delete", "session_id": SESSION}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    let queue = status(&daemon).await;
    assert_eq!(
        (&queue["pending"], &queue["failed"]),
        (&json!(0), &json!(0)),
        "{queue}"
    );
    assert_eq!(next(&daemon).await["state"], "ready");
    let daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
    assert_eq!(next(&daemon).await["state"], "ready");
    assert_eq!(stored(&daemon).await, 0);
    daemon.shutdown().await;
}

/// A second session of the project, on a route of its own.
const SECOND: &str = "second-session";
const SECOND_STATEMENT: &str = "Never push to the release branch by hand.";

async fn bind_second(daemon: &KernelDaemon) -> RouteHandle {
    let route = RouteHandle {
        channel: 8,
        epoch: 1,
    };
    let identity = RouteIdentity {
        project_root: daemon.project().to_path_buf(),
        harness: "pi".to_owned(),
        session: SECOND.to_owned(),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: std::collections::BTreeMap::new(),
    };
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    route
}

/// The second session offers its statement on its own route.
async fn offer_second(daemon: &KernelDaemon, route: RouteHandle) {
    let offered = daemon
        .call_on(
            route,
            json!({"method": "memory.capture", "session_id": SECOND, "messages": [
                {"id": "typed-2", "role": "user", "text": SECOND_STATEMENT},
            ]}),
        )
        .await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
}

/// The model answers slowly beside a second session: while the first session's call is out, the second session's
/// call for work answers `pending`, its statement rides in the first session's batch, and the one whole answer
/// stores each statement once.
#[tokio::test]
async fn a_second_sessions_statement_waits_behind_the_first_sessions_call_and_is_stored_once() {
    if ran_in_a_child(
        "a_second_sessions_statement_waits_behind_the_first_sessions_call_and_is_stored_once",
    ) {
        return;
    }
    let daemon = start(None).await;
    let second = bind_second(&daemon).await;
    daemon.call(offer()).await;
    offer_second(&daemon, second).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt = work["prompt"].as_str().unwrap();
    assert!(
        prompt.contains(STATEMENT) && prompt.contains(SECOND_STATEMENT),
        "the first session's batch holds both statements"
    );
    let waiting = daemon
        .call_on(
            second,
            json!({"method": "memory.capture.next", "session_id": SECOND, "model": MODEL}),
        )
        .await;
    assert_eq!(waiting["state"], "pending", "{waiting}");
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, STATEMENT).await, 1);
    assert_eq!(stored_of(&daemon, SECOND_STATEMENT).await, 1);
    daemon.shutdown().await;
}

/// The second session makes no call of its own. Its statement rides in the first session's batch, the first cut
/// answer of that batch is counted against it as against the first session's statement, and the first session's
/// later cut answers, each for one source alone, erase it as they erase the first session's. A start of the
/// daemon follows whenever every queued source is paused. Then the model answers whole, and the second session
/// asks for work itself.
#[tokio::test]
async fn a_second_sessions_statement_outlives_the_first_sessions_cut_answers() {
    if ran_in_a_child("a_second_sessions_statement_outlives_the_first_sessions_cut_answers") {
        return;
    }
    let mut daemon = start(None).await;
    let mut second = bind_second(&daemon).await;
    daemon.call(offer()).await;
    offer_second(&daemon, second).await;
    let (work, _) = dispatch(&daemon, End::Reported("model_failed")).await;
    assert_eq!(work["state"], "work", "{work}");
    let mut trail = format!(
        "status behind the first session's first cut answer: {}\n",
        status(&daemon).await
    );
    let (mut dispatches, mut starts) = (1, 0);
    while starts <= 12 {
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        let (work, _) = dispatch(&daemon, End::Reported("model_failed")).await;
        if work["state"] == "work" {
            dispatches += 1;
            continue;
        }
        if status(&daemon).await["pending"] == 0 {
            break;
        }
        daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
        second = bind_second(&daemon).await;
        starts += 1;
    }
    trail.push_str(&format!(
        "the first session's cut answers: {dispatches}, starts of the daemon: {starts}\n"
    ));
    trail.push_str(&format!("status behind them: {}\n", status(&daemon).await));
    let asked = daemon
        .call_on(
            second,
            json!({"method": "memory.capture.next", "session_id": SECOND, "model": MODEL}),
        )
        .await;
    trail.push_str(&format!(
        "the second session asks for work once the model answers: {}\n",
        asked["state"]
    ));
    let count = stored_of(&daemon, SECOND_STATEMENT).await;
    daemon.shutdown().await;
    assert_eq!(
        count, 1,
        "the second session's statement is stored once:\n{trail}"
    );
}

/// The other half of the question, a statement stored twice: the same text offered again under a second message
/// id behind its first capture, and typed again by a second session, is extracted again each time and stored once.
#[tokio::test]
async fn a_statement_offered_again_under_a_second_id_and_by_a_second_session_is_stored_once() {
    if ran_in_a_child(
        "a_statement_offered_again_under_a_second_id_and_by_a_second_session_is_stored_once",
    ) {
        return;
    }
    let daemon = start(None).await;
    daemon.call(offer()).await;
    let (_, settled) = dispatch(&daemon, End::Whole).await;
    assert_eq!(settled.unwrap()["state"], "processed");
    assert_eq!(stored(&daemon).await, 1);

    let again = daemon
        .call(
            json!({"method": "memory.capture", "session_id": SESSION, "messages": [
                {"id": "typed-1-again", "role": "user", "text": STATEMENT},
            ]}),
        )
        .await;
    assert_eq!(again["jobs"].as_array().map(Vec::len), Some(1), "{again}");
    let (work, settled) = dispatch(&daemon, End::Whole).await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(settled.unwrap()["state"], "processed");
    assert_eq!(stored(&daemon).await, 1);

    let second = bind_second(&daemon).await;
    let offered = daemon
        .call_on(
            second,
            json!({"method": "memory.capture", "session_id": SECOND, "messages": [
                {"id": "typed-2", "role": "user", "text": STATEMENT},
            ]}),
        )
        .await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
    let (work, settled) = dispatch(&daemon, End::Whole).await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(settled.unwrap()["state"], "processed");
    assert_eq!(stored(&daemon).await, 1);
    daemon.shutdown().await;
}

/// A fault reorders the queue: the call for the first statement reaches no provider, and while that statement
/// waits for its backoff the user types a correction of it, which is extracted and stored first. The extraction of
/// the first statement then offers the correction to the model as a stored statement it may replace, and the
/// daemon takes the replacement the model names, as a model names one for a message that contradicts a stored
/// statement: the statement the user typed first replaces the one the user typed to correct it.
#[tokio::test]
async fn a_correction_outlives_the_late_extraction_of_the_statement_it_corrects() {
    if ran_in_a_child("a_correction_outlives_the_late_extraction_of_the_statement_it_corrects") {
        return;
    }
    const FIRST: &str = "Use port 4321 for the staging server.";
    const CORRECTION: &str = "Use port 5000 for the staging server, not 4321.";
    let offer = |id: &str, text: &str| {
        json!({"method": "memory.capture", "session_id": SESSION, "messages": [
            {"id": id, "role": "user", "text": text},
        ]})
    };
    let daemon = start(None).await;
    daemon.call(offer("typed-1", FIRST)).await;
    let (work, settled) = dispatch(&daemon, End::Reported("provider_unavailable")).await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(settled.unwrap()["state"], "pending");

    // Inside the first statement's backoff of one second the queue holds one ripe source, the correction.
    daemon.call(offer("typed-2", CORRECTION)).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt = work["prompt"].as_str().unwrap();
    assert!(
        prompt.contains(CORRECTION) && !prompt.contains(FIRST),
        "{prompt}"
    );
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, CORRECTION).await, 1);

    kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    let offered = &prompt["existing_memories"][0];
    assert!(
        offered["content"].as_str().unwrap().contains(CORRECTION),
        "{prompt}"
    );
    let answer = json!({"version": 1, "decisions": [{"message_id": prompt["messages"][0]["id"], "memories": [{
        "category": "PROJECT_RULES",
        "content": FIRST,
        "quote": FIRST,
        "speaker": "user",
        "replaces": offered["id"],
    }]}]});
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let (first, correction) = (
        stored_of(&daemon, FIRST).await,
        stored_of(&daemon, CORRECTION).await,
    );
    daemon.shutdown().await;
    assert_eq!(
        correction, 1,
        "the correction is served behind the late extraction of the statement it corrects; the first statement \
         is served {first} times, and the correction was offered to its extraction as {offered}"
    );
}

/// The same replacement with no fault at all, where a project is worked from two harnesses: each harness has a
/// queue of its own. The first statement is typed in Pi and waits there, since Pi's queue is drained by Pi alone.
/// The correction is typed in an OpenCode session of the project and extracted there. Pi's drain follows, and the
/// first statement's extraction is offered the correction as a stored statement it may replace.
#[tokio::test]
async fn a_correction_typed_in_another_harness_outlives_the_late_extraction_of_the_statement_it_corrects()
 {
    if ran_in_a_child(
        "a_correction_typed_in_another_harness_outlives_the_late_extraction_of_the_statement_it_corrects",
    ) {
        return;
    }
    const FIRST: &str = "Use port 4321 for the staging server.";
    const CORRECTION: &str = "Use port 5000 for the staging server, not 4321.";
    let daemon = start(None).await;
    daemon
        .call(
            json!({"method": "memory.capture", "session_id": SESSION, "messages": [
                {"id": "typed-1", "role": "user", "text": FIRST},
            ]}),
        )
        .await;

    let opencode = RouteHandle {
        channel: 9,
        epoch: 1,
    };
    let identity = RouteIdentity {
        project_root: daemon.project().to_path_buf(),
        harness: "opencode".to_owned(),
        session: SECOND.to_owned(),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: std::collections::BTreeMap::new(),
    };
    assert!(matches!(
        daemon.handler().bind(opencode, identity).await,
        BindOutcome::Accept
    ));
    daemon
        .call_on(
            opencode,
            json!({"method": "memory.capture", "session_id": SECOND, "messages": [
                {"id": "typed-2", "role": "user", "text": CORRECTION},
            ]}),
        )
        .await;
    let work = daemon
        .call_on(
            opencode,
            json!({"method": "memory.capture.next", "session_id": SECOND, "model": MODEL}),
        )
        .await;
    assert_eq!(work["state"], "work", "{work}");
    let settled = daemon
        .call_on(
            opencode,
            json!({"method": "memory.capture.submit", "session_id": SECOND,
                "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, CORRECTION).await, 1);

    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    let offered = &prompt["existing_memories"][0];
    let answer = json!({"version": 1, "decisions": [{"message_id": prompt["messages"][0]["id"], "memories": [{
        "category": "PROJECT_RULES",
        "content": FIRST,
        "quote": FIRST,
        "speaker": "user",
        "replaces": offered["id"],
    }]}]});
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let (first, correction) = (
        stored_of(&daemon, FIRST).await,
        stored_of(&daemon, CORRECTION).await,
    );
    daemon.shutdown().await;
    assert_eq!(
        correction, 1,
        "the correction is served behind the late extraction of the statement it corrects; the first statement \
         is served {first} times, and the correction was offered to its extraction as {offered}"
    );
}
