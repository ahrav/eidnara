//! The capture queue at the joint of the changes that landed as one set on 26 December 2026: the ninth recorded
//! failure that abandons a source (#1680), a provider's status that counts as no failure (#1664), the retry's wait
//! held to 128 s against the clock (#1679, #1667) and the route opened with memory off (#1696). The set's fifth
//! change, the correction that outlives a late extraction (#1678), left the default branch again the same evening;
//! no test here rests on it.
//!
//! The tests of the outside seat `outside-attack-faults` (h145) of the portable memory interface campaign. Each puts
//! one daemon and the fixture host through a pair of faults that no one of those changes owned, prints what the queue
//! and the store hold behind it, and fails where a statement the user typed is lost, or is asked of the model with no
//! bound. The tests stand in the harness's place: they take the work of `memory.capture.next` and answer it with the
//! word a plugin gives the fault (`provider_unavailable` for a provider's status that names no window, as
//! `packages/pi-plugin/src/memory-capture-native.ts` reads one), or with the answer a model gives.
//!
//! Each test runs its daemon in a child process of its own: the summarizer chain is a setting of the user's tier, and
//! the tests step the wall clock through `kernel::test_clock`, which leaves the host's clock as it is.

#![cfg(unix)]

mod support;

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request};

const CHILD: &str = "EIDNARA_TEST_CAPTURE_JOINT_FAULTS_CHILD";
const MODEL: &str = "test/model";
const USER_TIER: &str = r#"{"history_summarizer": {"model": "test/model"}}"#;
/// Longer than the longest dispatch backoff, 128 s.
const PAST_THE_BACKOFF_MS: i64 = 129_000;
const HOUR_MS: i64 = 60 * 60 * 1000;
/// Longer than the pause behind a source's third and sixth failure, six hours.
const PAST_THE_PAUSE_MS: i64 = 6 * HOUR_MS + 1_000;
/// The route [`start`] binds, a Pi session's.
const PI: RouteHandle = RouteHandle {
    channel: 7,
    epoch: 1,
};

/// Whether this process is the parent of the test `name`: it then runs the test in a child whose user tier names
/// the summarizer chain, prints what the child printed, and fails where the child fails.
fn ran_in_a_child(name: &str) -> bool {
    ran_in_a_child_under(name, USER_TIER)
}

/// [`ran_in_a_child`] with `tier` as the user's configuration file.
fn ran_in_a_child_under(name: &str, tier: &str) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let output = support::user_tier_child::run_with_user_tier(name, CHILD, tier);
    print!("{}", String::from_utf8_lossy(&output.stdout));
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

/// Queues one message the user typed in the session of `route`.
async fn offer_on(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    id: &str,
    text: &str,
) -> Value {
    daemon
        .call_on(
            route,
            json!({"method": "memory.capture", "session_id": session, "messages": [
                {"id": id, "role": "user", "text": text},
            ]}),
        )
        .await
}

async fn offer(daemon: &KernelDaemon, id: &str, text: &str) {
    let offered = offer_on(daemon, (PI, SESSION), id, text).await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
}

async fn next(daemon: &KernelDaemon) -> Value {
    next_on(daemon, (PI, SESSION)).await
}

/// A whole answer for every message of `work`'s prompt, each memory quoting its own message, with the members
/// `links` gives for the message's text and the offered memories.
fn answer_with(work: &Value, links: impl Fn(&str, &Value) -> Value) -> String {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            let mut memory = json!({
                "category": "PROJECT_RULES",
                "content": message["text"],
                "quote": message["text"],
                "speaker": "user",
            });
            let links = links(
                message["text"].as_str().unwrap(),
                &prompt["existing_memories"],
            );
            for (name, value) in links.as_object().unwrap() {
                memory[name] = value.clone();
            }
            json!({"message_id": message["id"], "memories": [memory]})
        })
        .collect();
    json!({"version": 1, "decisions": decisions}).to_string()
}

fn whole_answer(work: &Value) -> String {
    answer_with(work, |_, _| json!({}))
}

/// Ends `work` with one of the contract's words for a failed call.
async fn report(daemon: &KernelDaemon, work: &Value, word: &str) -> Value {
    report_on(daemon, (PI, SESSION), work, word).await
}

async fn report_on(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    work: &Value,
    word: &str,
) -> Value {
    daemon
        .call_on(
            route,
            json!({"method": "memory.capture.submit", "session_id": session, "lease": work["lease"],
            "error": word}),
        )
        .await
}

/// Ends `work` with the model's answer `output`.
async fn answer(daemon: &KernelDaemon, work: &Value, output: String) -> Value {
    answer_on(daemon, (PI, SESSION), work, output).await
}

async fn answer_on(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    work: &Value,
    output: String,
) -> Value {
    let mut request = json!({"method": "memory.capture.submit", "session_id": session, "lease": work["lease"],
        "output": output});
    // The work of an observational route names no model.
    if let Some(model) = work.get("model") {
        request["model"] = model.clone();
    }
    daemon.call_on(route, request).await
}

/// One row of the capture queue: the message, then its dispatches, its recorded failures, whether it is completed,
/// whether it is abandoned, whether its text is kept, and its last error.
type Row = (String, u32, u32, bool, bool, bool, Option<String>);

/// Every row of the project's queue, first arrived first.
fn queue(daemon: &KernelDaemon) -> Vec<Row> {
    let store = daemon.memory_store().unwrap();
    let project = daemon.project_digest();
    store
        .with_conn_for_test(|conn| {
            conn.prepare(
                "SELECT message_id,attempts,failures,commit_seq IS NOT NULL,abandoned_at_ms IS NOT NULL,\
                 length(text)>0,last_error FROM memory_capture_jobs WHERE project=?1 ORDER BY rowid",
            )?
            .query_map([&project], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                ))
            })?
            .collect()
        })
        .unwrap()
}

/// The queue's rows as lines of a table.
fn table(daemon: &KernelDaemon) -> String {
    queue(daemon)
        .into_iter()
        .map(|(message, dispatches, failures, completed, abandoned, text, error)| {
            let state = match (completed, abandoned) {
                (true, _) => "completed",
                (_, true) => "abandoned",
                _ => "waits",
            };
            format!(
                "    {message}: {state}, {dispatches} dispatches, {failures} recorded failures, text {}, last error {}\n",
                if text { "kept" } else { "erased" },
                error.as_deref().unwrap_or("none"),
            )
        })
        .collect()
}

/// The rows that `surface` gives of the stored memories whose whole text is `statement`, as said by the user.
async fn rows_of(daemon: &KernelDaemon, surface: &str, statement: &str) -> Vec<Value> {
    let read = daemon.read(surface, None, None).await;
    let rows = (read["rows"].as_array()).unwrap_or_else(|| panic!("the read answers rows: {read}"));
    let stated = format!("User stated: {statement}");
    (rows.iter())
        .filter(|row| row["object"]["domain_id"] == "memory")
        .filter(|row| row["decision"]["payload"]["summary"] == stated.as_str())
        .cloned()
        .collect()
}

async fn stored_of(daemon: &KernelDaemon, statement: &str) -> usize {
    rows_of(daemon, "explicit_search", statement).await.len()
}

/// The id and the record of the one memory of `statement` that a next session is given unasked.
async fn record_of(daemon: &KernelDaemon, statement: &str) -> (Value, Value) {
    let rows = rows_of(daemon, "auto_inject", statement).await;
    let [row] = rows.as_slice() else {
        panic!("one memory holds {statement}: {rows:?}");
    };
    let record = row["decision"]["payload"]["rationale"].as_str().unwrap();
    (
        row["object"]["object_id"].clone(),
        serde_json::from_str(record).unwrap(),
    )
}

const RULE_A: &str = "Always run the tests with --locked.";

const MINUTE_MS: i64 = 60 * 1000;

/// A statement with five recorded failures waits in its backoff: three cut answers, the pause behind the third
/// waited out, and two more. The clock is then set `ahead_ms` ahead, where the model's sixth cut answer arrives,
/// and set right again. The model stays at fault for ten more minutes, in which the harness drains whenever the
/// longest backoff has passed, and answers whole from then on: the harness drains once more at once and once more
/// behind the pause of six hours.
///
/// Returns how many stored memories hold the statement, the calls of the model, and the queue's trail.
async fn a_sixth_failure_under_a_clock(ahead_ms: i64) -> (usize, u32, String) {
    let daemon = start(None).await;
    offer(&daemon, "typed-a", RULE_A).await;
    let mut calls = 0;
    for failure in 1..=5 {
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "failure {failure}: {work}");
        calls += 1;
        report(&daemon, &work, "model_failed").await;
        kernel::test_clock::step(if failure == 3 {
            PAST_THE_PAUSE_MS
        } else {
            PAST_THE_BACKOFF_MS
        });
    }
    let mut trail = format!("  in its backoff:\n{}", table(&daemon));

    kernel::test_clock::step(ahead_ms);
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "the sixth call: {work}");
    calls += 1;
    report(&daemon, &work, "model_failed").await;
    kernel::test_clock::step(-ahead_ms);
    trail.push_str(&format!(
        "  behind the sixth failure, the clock right again:\n{}",
        table(&daemon)
    ));

    let mut at_fault = 0;
    for _ in 0..(10 * MINUTE_MS / PAST_THE_BACKOFF_MS) {
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            at_fault += 1;
            report(&daemon, &work, "model_failed").await;
        }
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    trail.push_str(&format!(
        "  behind ten more minutes of a model at fault, {at_fault} calls:\n{}",
        table(&daemon)
    ));
    for wait in [0, PAST_THE_PAUSE_MS] {
        kernel::test_clock::step(wait);
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            answer(&daemon, &work, whole_answer(&work)).await;
        }
    }
    trail.push_str(&format!(
        "  behind the model's recovery and six hours:\n{}",
        table(&daemon)
    ));
    let stored = stored_of(&daemon, RULE_A).await;
    daemon.shutdown().await;
    (stored, calls, trail)
}

/// Pair 2, a clock set ahead and back while a source waits in its backoff with five recorded failures. The control
/// is a clock that does not move: the sixth failure pauses the statement for six hours, the ten minutes of a model
/// at fault cost no call, and the model's answer behind the pause stores the statement, at seven calls. Where the
/// clock read an hour ahead at the sixth failure and was set right behind it, the pause's end stands further ahead
/// than a pause lasts. The first claim behind it sets the end to six hours from its own clock, so the ten minutes cost
/// no call there either; read as holding nothing, such a pause would cost the seventh, eighth and ninth failure, and
/// the ninth abandons the statement. A clock that read two seconds ahead is the second control, which costs nothing
/// by either reading: the retry wait stored beside the pause, 32 s, outlasts the two seconds.
#[tokio::test]
async fn a_sixth_failure_under_a_clock_that_was_ahead_pauses_the_statement() {
    if ran_in_a_child("a_sixth_failure_under_a_clock_that_was_ahead_pauses_the_statement") {
        return;
    }
    let (stored, calls, trail) = a_sixth_failure_under_a_clock(0).await;
    println!("a clock that does not move: stored {stored} times behind {calls} calls\n{trail}");
    assert_eq!((stored, calls), (1, 7), "the control:\n{trail}");

    let mut lost = Vec::new();
    for ahead_ms in [HOUR_MS, 2_000] {
        let (stored, calls, trail) = a_sixth_failure_under_a_clock(ahead_ms).await;
        let run = format!(
            "a clock {ahead_ms} ms ahead at the sixth failure: stored {stored} times behind {calls} calls\n{trail}"
        );
        println!("{run}");
        if (stored, calls) != (1, 7) {
            lost.push(run);
        }
    }
    assert!(
        lost.is_empty(),
        "the statement outlives ten minutes of a model at fault behind its sixth failure:\n{}",
        lost.join("\n")
    );
}

const FIRST: &str = "Use port 4321 for the staging server.";
const CORRECTION: &str = "Use port 5000 for the staging server, not 4321.";
const OTHER_CORRECTION: &str = "Use port 6000 for the staging server, not 4321.";
/// A second session of the project, in OpenCode.
const SECOND: &str = "second-session";

/// Binds `session` of `harness` in the daemon's project.
async fn bind(daemon: &KernelDaemon, harness: &str, session: &str, channel: u16) -> RouteHandle {
    let route = RouteHandle { channel, epoch: 1 };
    let identity = route_identity(daemon.project(), harness, session);
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    route
}

/// Binds the OpenCode session [`SECOND`] of the daemon's project.
async fn bind_opencode(daemon: &KernelDaemon) -> RouteHandle {
    bind(daemon, "opencode", SECOND, 9).await
}

async fn next_on(daemon: &KernelDaemon, (route, session): (RouteHandle, &str)) -> Value {
    daemon
        .call_on(
            route,
            json!({"method": "memory.capture.next", "session_id": session, "model": MODEL}),
        )
        .await
}

/// Takes the next extraction work of the session and answers it whole, with the members `links` gives. Returns the
/// daemon's answer to the submission.
async fn extract_on(
    daemon: &KernelDaemon,
    session: (RouteHandle, &str),
    links: impl Fn(&str, &Value) -> Value,
) -> Value {
    let work = next_on(daemon, session).await;
    assert_eq!(work["state"], "work", "{work}");
    answer_on(daemon, session, &work, answer_with(&work, links)).await
}

/// Names the offered memory that holds [`FIRST`] as the one replaced.
fn replaces_the_first(_: &str, offered: &Value) -> Value {
    let first = offered
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["content"].as_str().unwrap().contains(FIRST))
        .unwrap_or_else(|| panic!("the first statement is offered: {offered}"));
    json!({"replaces": first["id"]})
}

/// The end of a call that the harness never reports: its process ended, and the daemon was started while the call
/// was out.
const UNREPORTED: &str = "no word";

/// The daemon's reading of the wall clock, the test's steps included, in Unix milliseconds.
fn now() -> i64 {
    let since_epoch = std::time::UNIX_EPOCH.elapsed().unwrap();
    i64::try_from(since_epoch.as_millis()).unwrap() + kernel::wall_clock_step_ms()
}

/// A statement is stored, and the user types a correction of it in Pi. `outage` calls for the correction's
/// extraction end as `word`, a call that reached no provider, one the harness cancelled or one it never reported, each
/// behind the wait of the one before. The next call is answered: the model
/// names the stored statement as the one the correction replaces. While that call is out, the user corrects the
/// same statement in an OpenCode session of the project, which OpenCode extracts and stores, so the statement Pi's
/// answer names has moved when the answer arrives.
///
/// Returns the daemon behind that answer, and its clock ahead of the answer and behind it.
async fn a_target_moved_behind(outage: u32, word: &str) -> (KernelDaemon, [i64; 2]) {
    let mut daemon = start(None).await;
    offer(&daemon, "typed-1", FIRST).await;
    let stored = extract_on(&daemon, (PI, SESSION), |_, _| json!({})).await;
    assert_eq!(stored["state"], "processed", "{stored}");
    assert_eq!(stored_of(&daemon, FIRST).await, 1);

    offer(&daemon, "typed-2", CORRECTION).await;
    for _ in 0..outage {
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "{work}");
        if word == UNREPORTED {
            // Nobody reports the call: the daemon is started while it is out, which drops its lease.
            daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
        } else {
            let failed = report(&daemon, &work, word).await;
            assert_eq!(failed["state"], "pending", "{failed}");
        }
        // Every third call that reaches no provider rests the source for longer than its backoff.
        kernel::test_clock::step(if word == "provider_unavailable" {
            PAST_THE_PAUSE_MS
        } else {
            PAST_THE_BACKOFF_MS
        });
    }
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let named = answer_with(&work, replaces_the_first);

    let opencode = (bind_opencode(&daemon).await, SECOND);
    let offered = offer_on(&daemon, opencode, "typed-3", OTHER_CORRECTION).await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
    let moved = extract_on(&daemon, opencode, replaces_the_first).await;
    assert_eq!(moved["state"], "processed", "{moved}");
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, OTHER_CORRECTION).await
        ),
        (0, 1),
        "OpenCode's correction took the first statement's place"
    );

    let ahead = now();
    let settled = answer(&daemon, &work, named).await;
    assert_eq!(settled["state"], "processed", "{settled}");
    (daemon, [ahead, now()])
}

/// The queue of [`a_target_moved_behind`] then drains with a model that answers whole.
///
/// Returns how many stored memories hold the Pi correction, the calls of the model that showed it, and the queue.
async fn a_correction_whose_target_moves_behind(outage: u32, word: &str) -> (usize, u32, String) {
    let (daemon, _) = a_target_moved_behind(outage, word).await;
    let (_, dispatches, failures, .., error) = queue(&daemon)
        .into_iter()
        .find(|row| row.0 == "typed-2")
        .unwrap();
    assert_eq!(
        (dispatches, failures, error.as_deref()),
        (outage + 1, 0, Some("reconciliation_conflict")),
        "the answer behind {outage} calls that end as {word} meets a conflict"
    );
    let mut calls = outage + 1;
    let mut trail = format!(
        "  behind the answer whose target moved:\n{}",
        table(&daemon)
    );
    // The model answers each later call whole, and names no statement.
    for _ in 0..4 {
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        let work = next(&daemon).await;
        if work["state"] != "work" {
            continue;
        }
        calls += 1;
        answer(&daemon, &work, whole_answer(&work)).await;
    }
    trail.push_str(&format!("  behind four more drains:\n{}", table(&daemon)));
    let stored = stored_of(&daemon, CORRECTION).await;
    daemon.shutdown().await;
    (stored, calls, trail)
}

/// The delay behind a conflict goes by the dispatches. Three calls are cancelled and the fourth is answered with a plan
/// whose target moved, the first plan of its source: the source waits 16 seconds, the delay of four dispatches, and not
/// the two of one plan. It is handed out at that deadline and not before.
#[tokio::test]
async fn a_conflict_waits_the_delay_of_its_dispatches_and_not_of_its_plans() {
    if ran_in_a_child("a_conflict_waits_the_delay_of_its_dispatches_and_not_of_its_plans") {
        return;
    }
    let (daemon, [ahead, behind]) = a_target_moved_behind(3, "cancelled").await;
    let store = daemon.memory_store().unwrap();
    let (dispatches, error, retry_at): (u32, String, i64) = store
        .with_conn_for_test(|conn| {
            conn.query_row(
                "SELECT attempts,last_error,retry_at_ms FROM memory_capture_jobs WHERE message_id='typed-2'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
        })
        .unwrap();
    assert_eq!((dispatches, error.as_str()), (4, "reconciliation_conflict"));
    assert!(
        behind - ahead < 14_000,
        "the answer took so long that a delay of two seconds would pass for one of 16"
    );
    assert!(
        (ahead + 16_000..=behind + 16_000).contains(&retry_at),
        "{retry_at} is 16 s behind a clock between {ahead} and {behind}"
    );
    let waits_at = |at: i64| {
        let ripe = store.pending_memory_captures(&daemon.project_digest(), "pi", at);
        ripe.unwrap().is_empty()
    };
    assert_eq!([retry_at - 1, retry_at].map(waits_at), [true, false]);

    // Eight seconds short of the deadline. The clock goes on between a step and the claim behind it, so a claim that
    // comes eight seconds late finds the source due.
    kernel::test_clock::step(retry_at - now() - 8_000);
    let mut work = next(&daemon).await;
    assert!(work["state"] == "pending" || now() >= retry_at, "{work}");
    if work["state"] == "pending" {
        kernel::test_clock::step(retry_at - now());
        work = next(&daemon).await;
    }
    assert_eq!(work["state"], "work", "{work}");
    drop(store);
    daemon.shutdown().await;
}

/// A provider that answers by a status and then well, or calls that are cancelled or that nobody reports, and behind
/// them an answer that names a statement which moved while the call was out. The conflict releases the plan, and the
/// source is extracted again, as in the control with no such call ahead. None of these calls counts towards the bound
/// of a frozen plan, so the first answer of the model is not the last, however many of them lie ahead.
#[tokio::test]
async fn a_correction_whose_target_moves_behind_an_outage_is_extracted_again() {
    if ran_in_a_child("a_correction_whose_target_moves_behind_an_outage_is_extracted_again") {
        return;
    }
    let mut lost = Vec::new();
    for (outage, word) in [
        (0, "cancelled"),
        (7, "cancelled"),
        (8, "cancelled"),
        (8, UNREPORTED),
        // Behind eight such calls the model is shown no stored statement, so that its answer can name none.
        (9, "provider_unavailable"),
    ] {
        let (stored, calls, trail) = a_correction_whose_target_moves_behind(outage, word).await;
        println!(
            "{outage} calls end as {word}: the correction is stored {stored} times behind {calls} calls\n{trail}"
        );
        if (stored, calls) != (1, outage + 2) {
            lost.push(format!(
                "behind {outage} calls that ended as {word}, {calls} calls in all:\n{trail}"
            ));
        }
    }
    assert!(
        lost.is_empty(),
        "the correction, which the model failed at no call, is stored once:\n{}",
        lost.join("\n")
    );
}

/// A statement is stored, and the user types a correction of it. `cut` answers for the correction are cut in their
/// stream, each behind the backoff of the one before, and the model then answers whole: it names the stored
/// statement as the one the correction replaces, also where the request does not show it that statement. Each request
/// that follows is answered with `link` and the first statement that it shows.
///
/// Returns, for the answered extraction and for each request behind it, how many stored memories it showed the model,
/// how many stored memories then hold the first statement and the correction, and the id of the correction. Beside them
/// stands what the first statement's record names in the end as contesting it, where it is stored still.
async fn a_correction_behind_cut_answers(
    cut: u32,
    link: &str,
) -> (Vec<(usize, [usize; 2], Value)>, Option<Value>) {
    let daemon = start(None).await;
    offer(&daemon, "typed-1", FIRST).await;
    let stored = extract_on(&daemon, (PI, SESSION), |_, _| json!({})).await;
    assert_eq!(stored["state"], "processed", "{stored}");
    let (first, _) = record_of(&daemon, FIRST).await;
    offer(&daemon, "typed-2", CORRECTION).await;
    for _ in 0..cut {
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "{work}");
        report(&daemon, &work, "model_failed").await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    let mut steps = Vec::new();
    loop {
        let work = next(&daemon).await;
        if work["state"] == "ready" {
            break;
        }
        assert_eq!(work["state"], "work", "{work}");
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        assert_eq!(prompt["messages"][0]["text"], CORRECTION, "{prompt}");
        // The category that the first answer gives the correction is the one that it is stored under.
        let category = match (link, steps.len()) {
            ("replaces under another category", 0) => "CONFIG_VALUES",
            _ => "PROJECT_RULES",
        };
        let link = if steps.is_empty() { "replaces" } else { link };
        let links = |_: &str, existing: &Value| {
            // The prompt names a shown statement by a short id, and the model can know the stored one from elsewhere.
            let target = existing.as_array().unwrap().first();
            let target = target.map_or(&first, |row| &row["id"]);
            match link {
                "contests" => json!({"contests": [target], "category": category}),
                "nothing" => json!({}),
                _ => json!({"replaces": target, "category": category}),
            }
        };
        let settled = answer(&daemon, &work, answer_with(&work, links)).await;
        assert_eq!(settled["state"], "processed", "{settled}");
        let stored = [
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await,
        ];
        // A next session is given each of them unasked.
        let given = rows_of(&daemon, "auto_inject", FIRST).await.len();
        assert_eq!(given, stored[0]);
        let (correction, _) = record_of(&daemon, CORRECTION).await;
        let existing = &prompt["existing_memories"];
        let bytes = ["system", "prompt"].map(|part| work[part].as_str().unwrap().len());
        println!(
            "{cut} cut answers, then {link}: the request of {bytes:?} bytes shows {existing}; stored: {stored:?}"
        );
        steps.push((existing.as_array().unwrap().len(), stored, correction));
    }
    let contest = match stored_of(&daemon, FIRST).await {
        0 => None,
        _ => Some(record_of(&daemon, FIRST).await.1["contested_by"]["memory"].clone()),
    };
    daemon.shutdown().await;
    (steps, contest)
}

/// Pair 4 from the model's side: a correction of an earlier text whose first answers the model cut. Behind none and
/// behind one cut answer the request shows the model the stored statement, the model names it as replaced, and the
/// correction takes its place. Behind two the request shows the model no stored statement, and the one that the answer
/// names all the same is not ended by it: the two stand beside each other. One further request then shows the model the
/// correction and that statement. Its answer ends the statement where it names it as replaced, has the statement shown
/// with its contest where it names it as contested or where the correction is stored under another category, and leaves
/// the two where it names nothing. The correction keeps its
/// row, and no request follows. A daemon that shows the third request a stored statement, or that keeps a target of its
/// answer, ends the statement there; one that asks no further request gives the next session both with no word.
#[tokio::test]
async fn a_correction_behind_two_cut_answers_gets_its_links_by_a_further_request() {
    if ran_in_a_child("a_correction_behind_two_cut_answers_gets_its_links_by_a_further_request") {
        return;
    }
    let (ended, beside) = ([0, 1], [1, 1]);
    for (cut, link, expected, is_contested) in [
        (0, "replaces", vec![(1, ended)], false),
        (1, "replaces", vec![(1, ended)], false),
        (2, "replaces", vec![(0, beside), (1, ended)], false),
        (2, "contests", vec![(0, beside), (1, beside)], true),
        (
            2,
            "replaces under another category",
            vec![(0, beside), (1, beside)],
            true,
        ),
        (2, "nothing", vec![(0, beside), (1, beside)], false),
    ] {
        let (steps, contest) = a_correction_behind_cut_answers(cut, link).await;
        let correction = steps[0].2.clone();
        let expected: Vec<_> = (expected.into_iter())
            .map(|(shown, stored)| (shown, stored, correction.clone()))
            .collect();
        assert_eq!(steps, expected, "behind {cut} cut answers, then {link}");
        let named = if is_contested {
            correction
        } else {
            Value::Null
        };
        let contest = contest.unwrap_or_default();
        assert_eq!(contest, named, "behind {cut} cut answers, then {link}");
    }
}

/// A daemon with `first` stored, and with the correction, typed in the session of `harness`, stored beside it behind two
/// answers cut in their stream. Returns the route and the id of that session too.
async fn a_correction_beside(
    first: &str,
    harness: &str,
) -> (KernelDaemon, (RouteHandle, &'static str)) {
    let daemon = start(None).await;
    offer(&daemon, "typed-1", first).await;
    extract_on(&daemon, (PI, SESSION), |_, _| json!({})).await;
    let session = match harness {
        "pi" => (PI, SESSION),
        harness => (bind(&daemon, harness, SECOND, 9).await, SECOND),
    };
    offer_on(&daemon, session, "typed-2", CORRECTION).await;
    for _ in 0..2 {
        report_on(
            &daemon,
            session,
            &next_on(&daemon, session).await,
            "model_failed",
        )
        .await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    let settled = extract_on(&daemon, session, |_, _| json!({})).await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, first).await, 1);
    assert_eq!(stored_of(&daemon, CORRECTION).await, 1);
    (daemon, session)
}

/// The further request of a statement that was read behind two failures is made once, whatever becomes of it, and the
/// two statements stand as they are stored. It is not made for a statement that no stored one shares a content word
/// with, nor on an observational route, whose work is made from its queued sources alone, nor behind a start of the
/// daemon. A daemon that asks again costs a call at each poll for as long as the model is at fault.
#[tokio::test]
async fn the_links_of_a_statement_are_asked_for_at_most_once() {
    if ran_in_a_child("the_links_of_a_statement_are_asked_for_at_most_once") {
        return;
    }
    for (stored, harness) in [(RULE_A, "pi"), (FIRST, daemon::OBSERVATIONAL_HARNESS)] {
        let (daemon, session) = a_correction_beside(stored, harness).await;
        let work = next_on(&daemon, session).await;
        assert_eq!(work["state"], "ready", "{stored} on {harness}: {work}");
        daemon.shutdown().await;
    }

    for end in [
        "model_failed",
        "cancelled",
        "words",
        "a route that goes",
        "a start",
    ] {
        let (mut daemon, _) = a_correction_beside(FIRST, "pi").await;
        if end == "a start" {
            daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
        } else {
            let other = bind(&daemon, "pi", "other-session", 9).await;
            let work = next_on(&daemon, (other, "other-session")).await;
            assert_eq!(work["state"], "work", "{end}: {work}");
            match end {
                // The lease of a route that is gone is free for the next claim.
                "a route that goes" => daemon.handler().route_gone(other).await,
                "words" => {
                    let words = "It replaces the first.".to_owned();
                    answer_on(&daemon, (other, "other-session"), &work, words).await;
                }
                word => {
                    report_on(&daemon, (other, "other-session"), &work, word).await;
                }
            }
        }
        for wait in [0, PAST_THE_PAUSE_MS] {
            kernel::test_clock::step(wait);
            let work = next(&daemon).await;
            assert_eq!(work["state"], "ready", "{end}, then {wait}: {work}");
        }
        assert_eq!(stored_of(&daemon, FIRST).await, 1, "{end}");
        assert_eq!(stored_of(&daemon, CORRECTION).await, 1, "{end}");
        daemon.shutdown().await;
    }
}

/// The further request asks what one stored statement replaces, so its answer ends nothing once that statement is out of
/// use, or its session is deleted. The statement is asked for from another session of the project, which ends the first
/// statement where nothing came between. A deletion of the session that typed the correction, ahead of the request or
/// while it is out, and a rejection of the correction while it is out each leave the first statement as it is.
#[tokio::test]
async fn the_links_of_a_statement_that_is_out_of_use_end_nothing() {
    if ran_in_a_child("the_links_of_a_statement_that_is_out_of_use_end_nothing") {
        return;
    }
    for (between, first) in [
        ("nothing", 0),
        ("a deletion ahead", 1),
        ("a deletion", 1),
        ("a rejection", 1),
    ] {
        let (daemon, _) = a_correction_beside(FIRST, "pi").await;
        let other = (
            bind(&daemon, "pi", "other-session", 9).await,
            "other-session",
        );
        let delete = async || {
            let delete = json!({"method": "session.delete", "session_id": SESSION});
            let deleted = daemon.call(delete).await;
            assert_eq!(deleted["ok"], true, "{deleted}");
        };
        if between == "a deletion ahead" {
            delete().await;
            let work = next_on(&daemon, other).await;
            assert_eq!(work["state"], "ready", "{work}");
        } else {
            let work = next_on(&daemon, other).await;
            assert_eq!(work["state"], "work", "{between}: {work}");
            match between {
                "a deletion" => delete().await,
                "a rejection" => {
                    let (correction, _) = record_of(&daemon, CORRECTION).await;
                    let reject = json!({"op": "disposition", "object_id": correction, "event": "explicit_reject"});
                    let mut request =
                        commit_request(daemon.project(), "reject", "reject", vec![reject]);
                    request["source_kind"] = json!("user");
                    request["intent"]["actor"] = json!("user:pi");
                    request["intent"]["cause"] = json!("/eidnara-memory-mark");
                    let marked = daemon.call(request).await;
                    assert_eq!(marked["state"]["kind"], "available", "{marked}");
                }
                _ => {}
            }
            let shown = |_: &str, existing: &Value| json!({"replaces": existing[0]["id"]});
            answer_on(&daemon, other, &work, answer_with(&work, shown)).await;
        }
        assert_eq!(stored_of(&daemon, FIRST).await, first, "{between}");
        daemon.shutdown().await;
    }
}

/// The answer to that further request names a stored statement that has a newer one. Where the user corrected the named
/// statement in another session while the request was out, the answer changes nothing. Where the user typed the named
/// statement behind the one that was read late, it stays and contests that one. A daemon that reads either answer as
/// the correction it says takes a newer statement of the user for an earlier one.
#[tokio::test]
async fn the_links_of_a_statement_end_no_newer_statement() {
    if ran_in_a_child("the_links_of_a_statement_end_no_newer_statement") {
        return;
    }
    let (daemon, _) = a_correction_beside(FIRST, "pi").await;
    let work = next(&daemon).await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, opencode, "typed-3", OTHER_CORRECTION).await;
    let first = |_: &str, existing: &Value| {
        let rows = existing.as_array().unwrap();
        let first = rows.iter().find(|row| row.to_string().contains(FIRST));
        json!({"replaces": first.expect("the first statement is shown")["id"]})
    };
    extract_on(&daemon, opencode, first).await;
    let settled = answer(&daemon, &work, answer_with(&work, first)).await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, FIRST).await, 0);
    for statement in [CORRECTION, OTHER_CORRECTION] {
        assert_eq!(
            record_of(&daemon, statement).await.1.get("contested_by"),
            None
        );
    }
    daemon.shutdown().await;

    let daemon = start(None).await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer(&daemon, "typed-1", CORRECTION).await;
    kernel::test_clock::step(1_000);
    offer_on(&daemon, opencode, "typed-2", OTHER_CORRECTION).await;
    extract_on(&daemon, opencode, |_, _| json!({})).await;
    for _ in 0..2 {
        report(&daemon, &next(&daemon).await, "model_failed").await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    extract_on(&daemon, (PI, SESSION), |_, _| json!({})).await;
    let shown = |_: &str, existing: &Value| json!({"replaces": existing[0]["id"]});
    let settled = extract_on(&daemon, (PI, SESSION), shown).await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let (later, record) = record_of(&daemon, OTHER_CORRECTION).await;
    assert_eq!(record.get("contested_by"), None, "{record}");
    let (_, record) = record_of(&daemon, CORRECTION).await;
    assert_eq!(record["contested_by"]["memory"], later, "{record}");
    daemon.shutdown().await;
}
