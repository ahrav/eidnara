//! A statement the user typed, queued for extraction while the model that extracts it is at fault.
//!
//! The harness runs the extraction model and tells the daemon how each call ended (`memory.capture.submit`). These
//! tests stand in the Pi plugin's place and report what that plugin reports for a fault of the model's endpoint:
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
//! The daemon counts the first three kinds against the source. The third and the sixth such failure pause it for six
//! hours, a start of the daemon ends the pause and keeps the count, and the ninth abandons it: its text is erased and
//! its identity is kept for thirty days, so the same message offered again is not queued again. A call that reaches no
//! provider counts nothing against it, so a statement typed during an outage is stored once the model answers.
//!
//! Each test starts the daemon in a child process of its own, because the summarizer chain that reads captured
//! text is set in the user's tier alone, and because the tests step the wall clock past the dispatch backoff.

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
        user_tier: true,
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
/// `faults` end its first dispatches, each behind the backoff of the one before. A start of the daemon follows every
/// `starts_every`th model failure, as a user's restart of a product that does not work does, and a start ends a
/// pause; where a third failure has no start behind it, the clock passes its pause of six hours. Then the model
/// answers whole, the harness offers the same message once more, and the daemon is started once more.
///
/// Returns how many sources waited behind each fault, how many stored memories hold the statement, and the trail of
/// the daemon's answers for a failure.
async fn waiting_and_stored_behind(
    faults: &[End],
    starts_every: Option<u32>,
) -> (Vec<i64>, usize, String) {
    let mut daemon = start(None).await;
    let offered = daemon.call(offer()).await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
    let mut waiting = Vec::new();
    let mut trail = String::new();
    let mut failures: u32 = 0;
    for (number, end) in faults.iter().enumerate() {
        let (work, settled) = dispatch(&daemon, *end).await;
        assert_eq!(
            work["state"],
            "work",
            "dispatch {} behind:\n{trail}",
            number + 1
        );
        trail.push_str(&format!(
            "dispatch {}: next {}, submit {}\n",
            number + 1,
            work["state"],
            settled.unwrap()["state"],
        ));
        waiting.push(status(&daemon).await["pending"].as_i64().unwrap());
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        if !matches!(end, End::Reported("provider_unavailable" | "cancelled")) {
            failures += 1;
            if starts_every.is_some_and(|every| failures.is_multiple_of(every)) {
                daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
            } else if failures.is_multiple_of(3) {
                kernel::test_clock::step(PAST_THE_PAUSE_MS);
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
    let count = stored_of(&daemon, STATEMENT).await;
    daemon.shutdown().await;
    (waiting, count, trail)
}

/// [`waiting_and_stored_behind`] with a start behind every third model failure, or with none.
async fn stored_behind(faults: &[End], restarts: bool) -> (usize, String) {
    let (_, count, trail) = waiting_and_stored_behind(faults, restarts.then_some(3)).await;
    (count, trail)
}

/// Nine failures of the model's own abandon the statement at the ninth and not before, and no later answer stores it.
async fn nine_failures_abandon_the_statement(end: End, starts_every: Option<u32>) {
    let (waiting, count, trail) = waiting_and_stored_behind(&[end; 9], starts_every).await;
    assert_eq!(
        waiting,
        [1, 1, 1, 1, 1, 1, 1, 1, 0],
        "the statement waits behind eight failures and is gone behind the ninth:\n{trail}"
    );
    assert_eq!(
        count, 0,
        "an abandoned statement is stored by no later answer:\n{trail}"
    );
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
/// headers, a proxy's page and an expired credential: `model_failed`.
#[tokio::test]
async fn nine_answers_cut_in_their_stream_abandon_a_typed_statement() {
    if ran_in_a_child("nine_answers_cut_in_their_stream_abandon_a_typed_statement") {
        return;
    }
    nine_failures_abandon_the_statement(End::Reported("model_failed"), Some(3)).await;
}

/// The daemon is started behind every second failure. A start that set the count back, to zero or to the last
/// pause, would send the statement to the model without end.
#[tokio::test]
async fn nine_cut_answers_with_a_start_behind_every_second_abandon_a_typed_statement() {
    if ran_in_a_child("nine_cut_answers_with_a_start_behind_every_second_abandon_a_typed_statement")
    {
        return;
    }
    nine_failures_abandon_the_statement(End::Reported("model_failed"), Some(2)).await;
}

/// The daemon runs on and is started by nobody: the nine cut answers lie over two pauses of six hours, a little
/// more than twelve hours of a model at fault.
#[tokio::test]
async fn nine_cut_answers_over_twelve_hours_of_one_daemon_abandon_a_typed_statement() {
    if ran_in_a_child("nine_cut_answers_over_twelve_hours_of_one_daemon_abandon_a_typed_statement")
    {
        return;
    }
    nine_failures_abandon_the_statement(End::Reported("model_failed"), None).await;
}

/// Nine answers are cut at the output limit, which the plugin reports as `output_limit`.
#[tokio::test]
async fn nine_answers_cut_at_the_output_limit_abandon_a_typed_statement() {
    if ran_in_a_child("nine_answers_cut_at_the_output_limit_abandon_a_typed_statement") {
        return;
    }
    nine_failures_abandon_the_statement(End::Reported("output_limit"), Some(3)).await;
}

/// Nine answers hold the first bytes of a document and no more, which the plugin submits as the output.
#[tokio::test]
async fn nine_answers_of_cut_text_abandon_a_typed_statement() {
    if ran_in_a_child("nine_answers_of_cut_text_abandon_a_typed_statement") {
        return;
    }
    nine_failures_abandon_the_statement(End::CutText, Some(3)).await;
}

/// Eight calls reach no provider, an outage of 255 s of backoff, and the first answer behind them is cut in its
/// stream. No start of the daemon and no pause lies between: the statement is at nine dispatches and one model
/// failure.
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

/// The first session's eight calls reach no provider and its ninth answer is cut, each for a batch that holds the
/// second session's statement as well. Once the model answers, the second session drains the queue, and each
/// statement is stored once.
#[tokio::test]
async fn a_second_sessions_statement_outlives_the_first_sessions_outage_and_its_cut_answer() {
    if ran_in_a_child(
        "a_second_sessions_statement_outlives_the_first_sessions_outage_and_its_cut_answer",
    ) {
        return;
    }
    let daemon = start(None).await;
    let second = bind_second(&daemon).await;
    daemon.call(offer()).await;
    offer_second(&daemon, second).await;
    for call in 1..=9 {
        let end = if call < 9 {
            "provider_unavailable"
        } else {
            "model_failed"
        };
        let (work, _) = dispatch(&daemon, End::Reported(end)).await;
        assert_eq!(work["state"], "work", "call {call}: {work}");
        let prompt = work["prompt"].as_str().unwrap();
        assert!(
            prompt.contains(STATEMENT) && prompt.contains(SECOND_STATEMENT),
            "call {call} holds both statements"
        );
        if call == 8 {
            // Calls that record no failure still double the wait, here to its longest, 128 s.
            kernel::test_clock::step(120_000);
            assert_eq!(next(&daemon).await["state"], "pending");
        }
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    let mut calls = 0;
    loop {
        let work = daemon
            .call_on(
                second,
                json!({"method": "memory.capture.next", "session_id": SECOND, "model": MODEL}),
            )
            .await;
        if work["state"] != "work" {
            assert_eq!(work["state"], "ready", "{work}");
            break;
        }
        calls += 1;
        let settled = daemon
            .call_on(
                second,
                json!({"method": "memory.capture.submit", "session_id": SECOND,
                    "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
            )
            .await;
        assert_eq!(settled["state"], "processed", "{settled}");
    }
    assert_eq!(
        (
            stored_of(&daemon, STATEMENT).await,
            stored_of(&daemon, SECOND_STATEMENT).await
        ),
        (1, 1),
        "each statement is stored once behind {calls} calls of the second session"
    );
    daemon.shutdown().await;
}

/// A pause ends at a batch: a statement whose third failure paused it is sent, once the pause ends, in one request
/// with a statement that has no failure, as at its first dispatch.
#[tokio::test]
async fn a_statement_behind_its_pause_shares_a_batch_with_one_typed_since() {
    if ran_in_a_child("a_statement_behind_its_pause_shares_a_batch_with_one_typed_since") {
        return;
    }
    let daemon = start(None).await;
    let second = bind_second(&daemon).await;
    daemon.call(offer()).await;
    for _ in 0..3 {
        let (work, _) = dispatch(&daemon, End::Reported("model_failed")).await;
        assert_eq!(work["state"], "work", "{work}");
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    assert_eq!(next(&daemon).await["state"], "pending");
    kernel::test_clock::step(PAST_THE_PAUSE_MS);
    offer_second(&daemon, second).await;
    let (work, settled) = dispatch(&daemon, End::Whole).await;
    let prompt = work["prompt"].as_str().unwrap();
    assert!(
        prompt.contains(STATEMENT) && prompt.contains(SECOND_STATEMENT),
        "{prompt}"
    );
    assert_eq!(settled.unwrap()["state"], "processed");
    assert_eq!(stored_of(&daemon, STATEMENT).await, 1);
    assert_eq!(stored_of(&daemon, SECOND_STATEMENT).await, 1);
    daemon.shutdown().await;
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
