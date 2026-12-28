//! A statement the user typed, queued for extraction while the model that extracts it is at fault.
//!
//! The harness runs the extraction model and tells the daemon how each call ended (`memory.capture.submit`). These
//! tests stand in the harness's place and submit that word themselves. Which word a plugin gives a fault of the
//! model's endpoint is the plugin's rule, and its own tests hold it:
//!
//! - `model_failed` and `output_limit`;
//! - text that is no document of the extraction contract, submitted as the output, which the daemon refuses as
//!   `extraction_failed`;
//! - `provider_unavailable`, for a call that reached no provider;
//! - `cancelled`, and no word at all for a call that is out when the daemon is started.
//!
//! The daemon counts the first two kinds against the source. The third and the sixth such failure pause it for six
//! hours, a start of the daemon ends the pause and keeps the count, and the ninth abandons it: its text is erased and
//! its identity is kept for thirty days, so the same message offered again is not queued again. A call that reaches no
//! provider, is cancelled or is never reported counts nothing against it, so a statement typed during an outage is
//! stored once the model answers.
//!
//! Each test starts the daemon in a child process of its own, because the summarizer chain that reads captured
//! text is set in the user's tier alone, and because the tests step the wall clock past the dispatch backoff.

#![cfg(unix)]

mod support;

use std::io::{BufRead as _, BufReader};
use std::process::Stdio;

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
/// The last line that a test of the log writes there.
const END: &str = "end of the child's reports";
/// The line that a test writes to the log between the eighth failure and the ninth.
const BEFORE_THE_NINTH: &str = "eight failures are recorded";

/// Whether this process is the parent of the test `name` ([`log_of_the_child`]).
fn ran_in_a_child(name: &str) -> bool {
    log_of_the_child(name).is_some()
}

/// The standard error of a child that runs the test `name` with a user tier that names the summarizer chain, up to
/// [`END`] where the child writes it. `None` in the child itself. Fails with the child's output where the child fails.
fn log_of_the_child(name: &str) -> Option<String> {
    if std::env::var_os(CHILD).is_some() {
        return None;
    }
    let config_home = tempfile::tempdir().unwrap();
    let config_dir = config_home.path().join("eidnara");
    std::fs::create_dir(&config_dir).unwrap();
    std::fs::write(
        config_dir.join("eidnara.jsonc"),
        format!(r#"{{ "history_summarizer": {{ "model": "{MODEL}" }} }}"#),
    )
    .unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("XDG_CONFIG_HOME", config_home.path())
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = BufReader::new(child.stderr.take().unwrap());
    let mut stderr = String::new();
    while !stderr.ends_with(&format!("{END}\n")) && log.read_line(&mut stderr).unwrap() > 0 {}
    // `wait_with_output` closes the child's standard input first.
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{stderr}"
    );
    Some(stderr)
}

/// Ends the log of a child whose parent reads it. The process stays until the parent has read this line: an exit drops
/// what is still queued.
fn end_the_log() {
    // If the [`END`] marker is lost, this 20-second timeout ends the child and so the parent's read.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(20));
        std::process::exit(1);
    });
    host_runtime::reportln!("{END}");
    std::io::stdin().read_line(&mut String::new()).unwrap();
}

/// The whole text of each line of `log` that tells of an abandoned source, and of each marker of a test, in their order.
/// A line that held anything of the statement, its project or its session beside the code would equal no expected one.
/// Fails where another line holds the statement or the session's id.
fn abandonments(log: &str) -> Vec<&str> {
    for private in [STATEMENT, SESSION] {
        assert!(!log.contains(private), "the log holds {private:?}:\n{log}");
    }
    log.lines()
        .map(|line| support::log_time::text_of(line).unwrap_or(line))
        .filter(|text| text.contains("source abandoned") || [BEFORE_THE_NINTH, END].contains(text))
        .collect()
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
    /// The harness never reports the call: the daemon is started while it is out, which drops its lease.
    Unreported,
}

/// Takes the next extraction work and ends it as `end`. Returns the daemon's two answers, the second where the call
/// is reported.
async fn dispatch(daemon: &KernelDaemon, end: End) -> (Value, Option<Value>) {
    let work = next(daemon).await;
    if work["state"] != "work" || matches!(end, End::Unreported) {
        return (work, None);
    }
    let settled = submit(daemon, &work, end).await;
    (work, Some(settled))
}

/// Ends `work` of the first session as `end`, and returns the daemon's answer.
async fn submit(daemon: &KernelDaemon, work: &Value, end: End) -> Value {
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
            submit["output"] = whole_answer(work);
        }
        End::Unreported => unreachable!("nobody submits a call that is never reported"),
    }
    daemon.call(submit).await
}

/// The text of each stored row of the domain `memory`. The statement's record of the domain `user-statements`, which
/// a capture writes beside its memory, is left out.
async fn memories(daemon: &KernelDaemon) -> Vec<String> {
    let read = daemon.read("explicit_search", None, None).await;
    read["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("the read answers rows: {read}"))
        .iter()
        .filter(|row| row["object"]["domain_id"] == "memory")
        .map(|row| {
            let summary = &row["decision"]["payload"]["summary"];
            summary.as_str().unwrap().to_owned()
        })
        .collect()
}

/// The stored memories whose whole text is `statement`, as said by the user.
async fn stored_of(daemon: &KernelDaemon, statement: &str) -> usize {
    let stated = format!("User stated: {statement}");
    let memories = memories(daemon).await;
    memories.iter().filter(|memory| **memory == stated).count()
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
/// `faults` end its first dispatches, each behind the backoff of the one before. A start of the daemon follows each
/// call that is never reported and keeps that dispatch's wait and both counts. A start also follows every
/// `starts_every`th model failure, as a user's restart of a product that does not work does, and a start ends a
/// pause; where a third failure has no start behind it, the clock passes its pause of six hours. Then the model
/// answers whole in the same run of the daemon: a statement with fewer than nine failures is extracted and stored
/// once, and one with nine is gone. Behind that, neither the same message offered once more nor one more start of the
/// daemon brings a request.
///
/// Returns how many sources the status counts as pending, completed and failed behind each fault, how many stored
/// memories hold the statement, and the trail of the daemon's answers for a failure.
async fn waiting_and_stored_behind(
    faults: &[End],
    starts_every: Option<u32>,
) -> (Vec<[i64; 3]>, usize, String) {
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
    let mut unanswered: u32 = 0;
    for (number, end) in (0_u32..).zip(faults) {
        let issued = now();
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
            settled.map_or(Value::Null, |answer| answer["state"].clone()),
        ));
        if matches!(end, End::Unreported) {
            daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
            // The start keeps the wait that the dispatch set, and both counts.
            let delay = 1_000 << number.min(7);
            assert_eq!(ripe(&daemon, issued + delay - 1), [], "{trail}");
            let waits = [("typed-1".to_owned(), number + 1, failures)];
            assert_eq!(ripe(&daemon, now() + delay), waits, "{trail}");
        }
        let counts = status(&daemon).await;
        waiting
            .push(["pending", "completed", "failed"].map(|count| counts[count].as_i64().unwrap()));
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        // A call that reached no provider moves the source to its next rest, and records nothing.
        if matches!(end, End::Reported("provider_unavailable")) {
            unanswered += 1;
            if (failures + unanswered).is_multiple_of(3) {
                assert_eq!(
                    next(&daemon).await["state"],
                    "pending",
                    "it rests:\n{trail}"
                );
                kernel::test_clock::step(PAST_THE_PAUSE_MS);
            }
        }
        if !matches!(
            end,
            End::Reported("provider_unavailable" | "cancelled") | End::Unreported
        ) {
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
    // The model answers again. An open of the store ends a pause, so none lies between.
    let (work, settled) = dispatch(&daemon, End::Whole).await;
    trail.push_str(&format!(
        "the model answers again: next {}, submit {settled:?}\n",
        work["state"],
    ));
    let count = usize::from(failures < 9);
    if count == 1 {
        assert_eq!(work["state"], "work", "{trail}");
        assert_eq!(settled.unwrap()["state"], "processed", "{trail}");
    } else {
        assert_eq!(work["state"], "ready", "{trail}");
    }
    assert_eq!(stored_of(&daemon, STATEMENT).await, count, "{trail}");
    // The harness offers the same message again, as it does when its transcript is read again.
    let again = daemon.call(offer()).await;
    assert_eq!(again["jobs"], offered["jobs"], "{trail}");
    assert_eq!(next(&daemon).await["state"], "ready", "{trail}");
    let daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
    assert_eq!(next(&daemon).await["state"], "ready", "{trail}");
    trail.push_str(&format!("status at the end: {}\n", status(&daemon).await));
    assert_eq!(memories(&daemon).await.len(), count, "{trail}");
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
    let mut expected = [[1, 0, 1]; 9];
    expected[8] = [0, 0, 1];
    assert_eq!(
        waiting, expected,
        "the statement waits behind eight failures and is abandoned, not completed, by the ninth:\n{trail}"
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
    if let Some(log) = log_of_the_child("nine_calls_that_reach_no_provider_keep_a_typed_statement")
    {
        assert_eq!(abandonments(&log), [END], "{log}");
        return;
    }
    let (count, trail) = stored_behind(&[End::Reported("provider_unavailable"); 9], true).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
    end_the_log();
}

/// The second control. Four calls are cancelled and four are never reported, by turns, and eight cut answers follow
/// over two pauses: sixteen dispatches hold eight failures, so the statement still waits and the model's next answer
/// stores it once. Were a cancelled or an unreported call counted, the statement would be paused among those calls
/// or abandoned by a cut answer.
#[tokio::test]
async fn cancelled_and_unreported_calls_spend_none_of_a_typed_statements_nine() {
    if ran_in_a_child("cancelled_and_unreported_calls_spend_none_of_a_typed_statements_nine") {
        return;
    }
    let faults: Vec<End> = [End::Reported("cancelled"), End::Unreported]
        .into_iter()
        .cycle()
        .take(8)
        .chain([End::Reported("model_failed"); 8])
        .collect();
    let (count, trail) = stored_behind(&faults, false).await;
    assert_eq!(count, 1, "the statement is stored once:\n{trail}");
}

/// Nine calls end as `model_failed`, with a start of the daemon behind every third.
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

/// Nine calls end as `output_limit`.
#[tokio::test]
async fn nine_answers_cut_at_the_output_limit_abandon_a_typed_statement() {
    if let Some(log) =
        log_of_the_child("nine_answers_cut_at_the_output_limit_abandon_a_typed_statement")
    {
        let line = "daemon: memory capture source abandoned: output_limit";
        assert_eq!(abandonments(&log), [line, END], "{log}");
        return;
    }
    nine_failures_abandon_the_statement(End::Reported("output_limit"), Some(3)).await;
    end_the_log();
}

/// Nine answers hold the first bytes of a document and no more, submitted as the output.
#[tokio::test]
async fn nine_answers_of_cut_text_abandon_a_typed_statement() {
    if let Some(log) = log_of_the_child("nine_answers_of_cut_text_abandon_a_typed_statement") {
        let line = "daemon: memory capture source abandoned: extraction_failed";
        assert_eq!(abandonments(&log), [line, END], "{log}");
        return;
    }
    nine_failures_abandon_the_statement(End::CutText, Some(3)).await;
    end_the_log();
}

/// The daemon records each oversized-prompt failure during `memory.capture.next`.
#[tokio::test]
async fn nine_claims_of_a_source_too_large_to_send_abandon_it() {
    if let Some(log) = log_of_the_child("nine_claims_of_a_source_too_large_to_send_abandon_it") {
        let line = "daemon: memory capture source abandoned: source_too_large";
        assert_eq!(abandonments(&log), [line, END], "{log}");
        return;
    }
    let daemon = start(None).await;
    let mut offered = offer();
    // JSON writes U+0001 as six bytes, so 48 KiB of it exceed the prompt's limit of 240 KiB.
    offered["messages"][0]["text"] = json!("\u{1}".repeat(48 * 1024));
    daemon.call(offered).await;
    for claim in 1..=9 {
        assert_eq!(next(&daemon).await["state"], "pending", "claim {claim}");
        kernel::test_clock::step(PAST_THE_PAUSE_MS);
    }
    assert_eq!(next(&daemon).await["state"], "ready");
    daemon.shutdown().await;
    end_the_log();
}

/// The failure that abandons a statement leaves one line in the daemon's log, and none of the eight before it does.
#[tokio::test]
async fn the_ninth_failure_writes_one_line_and_no_earlier_one_does() {
    if let Some(log) = log_of_the_child("the_ninth_failure_writes_one_line_and_no_earlier_one_does")
    {
        let line = "daemon: memory capture source abandoned: model_failed";
        assert_eq!(abandonments(&log), [BEFORE_THE_NINTH, line, END], "{log}");
        return;
    }
    let daemon = start(None).await;
    daemon.call(offer()).await;
    for failure in 1..=9 {
        if failure == 9 {
            host_runtime::reportln!("{BEFORE_THE_NINTH}");
        }
        let (work, settled) = dispatch(&daemon, End::Reported("model_failed")).await;
        assert_eq!(work["state"], "work", "failure {failure}: {work}");
        assert_eq!(settled.unwrap()["state"], "pending", "failure {failure}");
        kernel::test_clock::step(PAST_THE_PAUSE_MS);
    }
    assert_eq!(next(&daemon).await["state"], "ready");
    daemon.shutdown().await;
    end_the_log();
}

/// Eight calls reach no provider, with a rest behind the third and the sixth, and the first answer behind them is cut
/// in its stream. No start of the daemon lies between: the statement is at nine dispatches and one model failure.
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
        principal: None,
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: std::collections::BTreeMap::new(),
        provider_addresses: Default::default(),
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

/// The daemon's reading of the wall clock, the test's steps included, in Unix milliseconds.
fn now() -> i64 {
    let since_epoch = std::time::UNIX_EPOCH.elapsed().unwrap();
    i64::try_from(since_epoch.as_millis()).unwrap() + kernel::wall_clock_step_ms()
}

/// The sources that wait for extraction and are ripe at `at`, oldest first, as their message, dispatches and failures.
fn ripe(daemon: &KernelDaemon, at: i64) -> Vec<(String, u32, u32)> {
    let store = daemon.memory_store().unwrap();
    let jobs = store.pending_memory_captures(&daemon.project_digest(), "pi", at);
    jobs.unwrap()
        .into_iter()
        .map(|job| (job.message_id, job.attempts, job.failures))
        .collect()
}

/// The first session's six calls reach no provider and its seventh answer is cut. The first call is for a batch that
/// holds the second session's statement as well. Behind it each statement goes alone, the older one first, and rests
/// behind its third call. Behind the rests both go together once more. While a call is out, the second session gets no
/// work, though its source is past the delay of that dispatch, which the dispatch itself sets, for a call that is never
/// reported. Each end doubles the wait of what it held, and the one cut answer counts against its own source. Once the
/// model answers, the second session drains the queue, one source a request as behind any one end without an answer, and
/// each statement is stored once.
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
    let next_second =
        json!({"method": "memory.capture.next", "session_id": SECOND, "model": MODEL});
    let (mut dispatches, mut failures, mut rests) = ([0_u32; 2], [0_u32; 2], [false; 2]);
    // What each call holds of the two, and which of them rests behind it.
    for (call, (held, rests_now)) in [
        ([true, true], None),
        ([true, false], None),
        ([true, false], Some(0)),
        ([false, true], None),
        ([false, true], Some(1)),
        ([true, true], None),
        ([true, false], None),
    ]
    .into_iter()
    .enumerate()
    {
        if rests == [true; 2] {
            let resting = next(&daemon).await;
            assert_eq!(resting["state"], "pending", "both rest: {resting}");
            kernel::test_clock::step(PAST_THE_PAUSE_MS);
            rests = [false; 2];
        }
        let end = if call == 6 {
            "model_failed"
        } else {
            "provider_unavailable"
        };
        let first = usize::from(!held[0]);
        let delay = 1_000 << dispatches[first].min(7);
        let issued = now();
        let work = next(&daemon).await;
        let handed = now();
        assert_eq!(work["state"], "work", "call {call}: {work}");
        let prompt = work["prompt"].as_str().unwrap();
        assert_eq!(
            [STATEMENT, SECOND_STATEMENT].map(|statement| prompt.contains(statement)),
            held,
            "call {call}"
        );
        for (count, held) in dispatches.iter_mut().zip(held) {
            *count += u32::from(held);
        }
        let rows = |listed: [bool; 2], failures: [u32; 2]| -> Vec<(String, u32, u32)> {
            (0..2)
                .filter(|at| listed[*at])
                .map(|at| (format!("typed-{}", at + 1), dispatches[at], failures[at]))
                .collect()
        };
        let awake = rests.map(|rests| !rests);
        let left_out = [0, 1].map(|at: usize| awake[at] && !held[at]);
        assert_eq!(
            ripe(&daemon, issued + delay - 1),
            rows(left_out, failures),
            "call {call} is out"
        );
        assert_eq!(
            ripe(&daemon, handed + delay),
            rows(awake, failures),
            "call {call} is out"
        );
        // The lease runs on monotonic time, which no step moves.
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        assert_eq!(ripe(&daemon, now()), rows(awake, failures));
        let waiting = daemon.call_on(second, next_second.clone()).await;
        assert_eq!(waiting["state"], "pending", "call {call} is out: {waiting}");

        let before = now();
        submit(&daemon, &work, End::Reported(end)).await;
        let after = now();
        if let Some(at) = rests_now {
            rests[at] = true;
        }
        if end == "model_failed" {
            failures[first] += 1;
        }
        let awake = rests.map(|rests| !rests);
        assert_eq!(
            ripe(&daemon, before + delay - 1),
            rows(left_out, failures),
            "behind call {call}"
        );
        assert_eq!(
            ripe(&daemon, after + delay),
            rows(awake, failures),
            "behind call {call}"
        );
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    for (own, other) in [(STATEMENT, SECOND_STATEMENT), (SECOND_STATEMENT, STATEMENT)] {
        let work = daemon.call_on(second, next_second.clone()).await;
        assert_eq!(work["state"], "work", "{work}");
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let messages = prompt["messages"].to_string();
        assert!(
            messages.contains(own) && !messages.contains(other),
            "{messages}"
        );
        let settled = daemon
            .call_on(
                second,
                json!({"method": "memory.capture.submit", "session_id": SECOND,
                    "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
            )
            .await;
        assert_eq!(settled["state"], "processed", "{settled}");
        assert_eq!(stored_of(&daemon, own).await, 1);
    }
    let drained = daemon.call_on(second, next_second).await;
    assert_eq!(drained["state"], "ready", "{drained}");
    assert_eq!(memories(&daemon).await.len(), 2);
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
