//! The capture queue at the joint of two faults that no one change of the queue owns: an outage of the model's
//! provider, a cancel or an end that nobody reports, and behind it a correction whose target another harness moved.
//!
//! Each test puts one daemon and the fixture host through a pair of faults, prints what the queue and the store hold
//! behind it, and fails where a statement the user typed is lost, or is asked of the model with no bound. The tests
//! stand in the harness's place: they take the work of `memory.capture.next` and answer it with the word a plugin
//! gives the fault, or with the answer a model gives.
//!
//! Each test runs its daemon in a child process of its own: the summarizer chain is a setting of the user's tier, and
//! the tests step the wall clock through `kernel::test_clock`, which leaves the host's clock as it is.

#![cfg(unix)]

mod support;

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};

const CHILD: &str = "EIDNARA_TEST_CAPTURE_JOINT_FAULTS_CHILD";
const MODEL: &str = "test/model";
const USER_TIER: &str = r#"{"history_summarizer": {"model": "test/model"}}"#;
/// Longer than the longest dispatch backoff, 128 s.
const PAST_THE_BACKOFF_MS: i64 = 129_000;
const HOUR_MS: i64 = 60 * 60 * 1000;
/// Longer than the longest rest of a source whose calls reach no provider, six hours.
const PAST_THE_PAUSE_MS: i64 = 6 * HOUR_MS + 1_000;
/// The route [`start`] binds, a Pi session's.
const PI: RouteHandle = RouteHandle {
    channel: 7,
    epoch: 1,
};

/// Whether this process is the parent of the test `name`: it then runs the test in a child whose user tier names
/// the summarizer chain, prints what the child printed, and fails where the child fails.
fn ran_in_a_child(name: &str) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let output = support::user_tier_child::run_with_user_tier(name, CHILD, USER_TIER);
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
    daemon
        .call(json!({"method": "memory.capture.next", "session_id": SESSION, "model": MODEL}))
        .await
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
    daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "error": word}),
        )
        .await
}

/// Ends `work` with the model's answer `output`.
async fn answer(daemon: &KernelDaemon, work: &Value, output: String) -> Value {
    daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": output}),
        )
        .await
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

/// The stored memories of the project, each by its text.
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

const FIRST: &str = "Use port 4321 for the staging server.";
const CORRECTION: &str = "Use port 5000 for the staging server, not 4321.";
const OTHER_CORRECTION: &str = "Use port 6000 for the staging server, not 4321.";
/// A second session of the project, in OpenCode.
const SECOND: &str = "second-session";

/// Binds the OpenCode session [`SECOND`] of the daemon's project.
async fn bind_opencode(daemon: &KernelDaemon) -> RouteHandle {
    let route = RouteHandle {
        channel: 9,
        epoch: 1,
    };
    let identity = route_identity(daemon.project(), "opencode", SECOND);
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    route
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
    (route, session): (RouteHandle, &str),
    links: impl Fn(&str, &Value) -> Value,
) -> Value {
    let work = next_on(daemon, (route, session)).await;
    assert_eq!(work["state"], "work", "{work}");
    daemon
        .call_on(
            route,
            json!({"method": "memory.capture.submit", "session_id": session, "lease": work["lease"],
                "model": work["model"], "output": answer_with(&work, links)}),
        )
        .await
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

/// A statement is stored, and the user types a correction of it in Pi. `outage` calls for the correction's
/// extraction end as `word`, a call that reached no provider, one the harness cancelled or one it never reported, each
/// behind the wait of the one before. The next call is answered: the model
/// names the stored statement as the one the correction replaces. While that call is out, the user corrects the
/// same statement in an OpenCode session of the project, which OpenCode extracts and stores, so the statement Pi's
/// answer names has moved when the answer arrives. The queue then drains with a model that answers whole.
///
/// Returns how many stored memories hold the Pi correction, the calls of the model that showed it, and the queue.
async fn a_correction_whose_target_moves_behind(outage: u32, word: &str) -> (usize, u32, String) {
    let mut daemon = start(None).await;
    offer(&daemon, "typed-1", FIRST).await;
    let stored = extract_on(&daemon, (PI, SESSION), |_, _| json!({})).await;
    assert_eq!(stored["state"], "processed", "{stored}");
    assert_eq!(stored_of(&daemon, FIRST).await, 1);

    offer(&daemon, "typed-2", CORRECTION).await;
    let mut calls = 0;
    for _ in 0..outage {
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "{work}");
        calls += 1;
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
    calls += 1;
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

    let settled = answer(&daemon, &work, named).await;
    assert_eq!(settled["state"], "processed", "{settled}");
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
