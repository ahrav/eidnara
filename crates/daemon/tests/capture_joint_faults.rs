//! The capture queue at the joint of five changes that landed as one set on 26 December 2026: the ninth recorded
//! failure that abandons a source (#1680), a provider's status that counts as no failure (#1664), the retry's wait
//! held to 128 s against the clock (#1679, #1667), the route opened with memory off (#1696) and the correction that
//! outlives a late extraction (#1678).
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
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, retire_decision};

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

/// The daemon's reading of the wall clock, the test's steps included, in Unix milliseconds.
fn now() -> i64 {
    let since_epoch = std::time::UNIX_EPOCH.elapsed().unwrap();
    i64::try_from(since_epoch.as_millis()).unwrap() + kernel::wall_clock_step_ms()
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

/// The messages of `work`'s prompt, as the model is shown them.
fn shown(work: &Value) -> Vec<(String, String)> {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            (
                message["id"].as_str().unwrap().to_owned(),
                message["text"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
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

const RULE_A: &str = "Always run the tests with --locked.";
const RULE_B: &str = "Never push to the release branch by hand.";
const RULE_C: &str = "Keep the changelog in docs/CHANGES.md.";
const TYPED: [(&str, &str); 3] = [
    ("typed-a", RULE_A),
    ("typed-b", RULE_B),
    ("typed-c", RULE_C),
];
const DAY_MS: i64 = 24 * HOUR_MS;

/// What a run against a provider at fault cost and left.
struct Cost {
    /// The requests sent to the model.
    calls: u32,
    /// The requests that showed the model each of [`TYPED`], by its place.
    shown: [u32; 3],
    /// How many stored memories hold each of [`TYPED`].
    stored: [usize; 3],
    table: String,
}

/// Types [`TYPED`] in one session and drains the queue against a provider that answers each request by `end`:
/// `Some(word)` ends the call with that word of the contract, `None` answers it whole. A drain follows each end
/// once the longest backoff has passed, `drains` of them, or as many as fit `until_ms` of the daemon's clock where
/// that is longer; the harness offers the first message again every hour, as it does when it reads its transcript
/// again, which is the one call that lets the queue expire what waited seven days.
async fn drained_against(
    end: impl Fn(&[(String, String)]) -> Option<&'static str>,
    drains: u32,
    until_ms: i64,
) -> Cost {
    let daemon = start(None).await;
    for (id, text) in TYPED {
        offer(&daemon, id, text).await;
    }
    let started = now();
    let (mut calls, mut shown_each, mut drained, mut offered) = (0, [0; 3], 0, started);
    while drained < drains || now() - started < until_ms {
        drained += 1;
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            let shown = shown(&work);
            for (place, (_, text)) in TYPED.iter().enumerate() {
                shown_each[place] += u32::from(shown.iter().any(|(_, held)| held == text));
            }
            match end(&shown) {
                Some(word) => report(&daemon, &work, word).await,
                None => answer(&daemon, &work, whole_answer(&work)).await,
            };
        }
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        if now() - offered >= HOUR_MS {
            offered = now();
            offer_on(&daemon, (PI, SESSION), TYPED[0].0, TYPED[0].1).await;
        }
    }
    let mut stored = [0; 3];
    for (place, (_, text)) in TYPED.iter().enumerate() {
        stored[place] = stored_of(&daemon, text).await;
    }
    let table = table(&daemon);
    daemon.shutdown().await;
    Cost {
        calls,
        shown: shown_each,
        stored,
        table,
    }
}

/// The provider's answer to a request that holds the second typed text: a status that names no window, which the
/// plugins report as `provider_unavailable`. Every other request it answers whole.
fn refuses_the_second(shown: &[(String, String)]) -> Option<&'static str> {
    shown
        .iter()
        .any(|(_, text)| text == RULE_B)
        .then_some("provider_unavailable")
}

fn print_cost(title: &str, cost: &Cost) {
    println!(
        "{title}\n  model calls: {}; calls that showed each text: {:?}; stored memories of each text: {:?}\n{}",
        cost.calls, cost.shown, cost.stored, cost.table
    );
}

/// Pair 1, a provider that answers by a status, well, and by a status again, with three texts queued: the status
/// stands on the second text, as a provider's refusal of one text's content does, and the texts beside it are
/// answered well whenever they are asked without it.
///
/// The control is the same refusal reported as `model_failed`, the word for a refused prompt: the batch's one
/// failure sends each text alone, the first and the third are stored by their second call, and the second is
/// paused by its third failure, the six hours of which the 52 minutes do not reach. Reported as `provider_unavailable`, the refusal counts as no failure, so the
/// three stay one batch: each of 24 drains over 52 minutes asks all three, and none is stored.
#[tokio::test]
async fn a_text_the_provider_refuses_by_a_status_holds_back_no_other_text() {
    if ran_in_a_child("a_text_the_provider_refuses_by_a_status_holds_back_no_other_text") {
        return;
    }
    let refused_as_the_models =
        |shown: &[(String, String)]| refuses_the_second(shown).map(|_| "model_failed");
    let control = drained_against(refused_as_the_models, 24, 0).await;
    print_cost("the refusal reported as model_failed, 24 drains:", &control);
    assert_eq!(
        (control.stored, control.shown),
        ([1, 0, 1], [2, 3, 2]),
        "the control: the texts beside the refused one are stored once, by their second call"
    );

    let held = drained_against(refuses_the_second, 24, 0).await;
    print_cost(
        "the refusal reported as provider_unavailable, 24 drains:",
        &held,
    );
    assert_eq!(
        [held.stored[0], held.stored[2]],
        [1, 1],
        "the first and the third text, which no provider refused, are stored behind {} calls that showed them \
         {:?} times:\n{}",
        held.calls,
        held.shown,
        held.table
    );
}

/// The same provider for the seven days a source waits at most. The harness drains whenever the backoff has
/// passed and offers its transcript again every hour.
#[tokio::test]
async fn a_text_the_provider_refuses_by_a_status_costs_a_bounded_number_of_calls() {
    if ran_in_a_child("a_text_the_provider_refuses_by_a_status_costs_a_bounded_number_of_calls") {
        return;
    }
    let week = drained_against(refuses_the_second, 0, 7 * DAY_MS + 3 * HOUR_MS).await;
    print_cost(
        "the refusal reported as provider_unavailable, seven days and three hours:",
        &week,
    );
    assert!(
        week.stored[0] == 1 && week.stored[2] == 1 && week.calls <= 3 * 9,
        "the first and the third text are stored, and the three texts cost at most nine calls each: {} calls \
         showed them {:?} times and stored {:?}:\n{}",
        week.calls,
        week.shown,
        week.stored,
        week.table
    );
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

/// A statement is stored, and the user types a correction of it in Pi. `outage` calls for the correction's
/// extraction end as `word`, a call that reached no provider or one the harness cancelled, each behind the backoff
/// of the one before. The next call is answered: the model
/// names the stored statement as the one the correction replaces. While that call is out, the user corrects the
/// same statement in an OpenCode session of the project, which OpenCode extracts and stores, so the statement Pi's
/// answer names has moved when the answer arrives. The queue then drains with a model that answers whole.
///
/// Returns how many stored memories hold the Pi correction, the calls of the model that showed it, and the queue.
async fn a_correction_whose_target_moves_behind(outage: u32, word: &str) -> (usize, u32, String) {
    let daemon = start(None).await;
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
        let failed = report(&daemon, &work, word).await;
        assert_eq!(failed["state"], "pending", "{failed}");
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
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

/// Pair 1 with pair 4's correction: a provider that answers by a status and then well, where the answer names a
/// statement that moved while the call was out. A conflict of that kind releases the plan, and the source is
/// extracted again: the control, with no outage ahead, stores the correction by its second call, and so does a run
/// with seven calls ahead that reached no provider. Such a call counts no failure against the source, yet each is a
/// dispatch, and a conflict met at nine dispatches abandons the source: behind eight such calls, 255 s of backoff,
/// the first answer of the model is the last. Eight calls that the harness cancelled, as a session that closes
/// during its call does, spend the same.
#[tokio::test]
async fn a_correction_whose_target_moves_behind_an_outage_is_extracted_again() {
    if ran_in_a_child("a_correction_whose_target_moves_behind_an_outage_is_extracted_again") {
        return;
    }
    let mut lost = Vec::new();
    for (outage, word, held) in [
        (0, "provider_unavailable", true),
        (7, "provider_unavailable", true),
        (8, "provider_unavailable", false),
        (8, "cancelled", false),
    ] {
        let (stored, calls, trail) = a_correction_whose_target_moves_behind(outage, word).await;
        println!(
            "{outage} calls end as {word}: the correction is stored {stored} times behind {calls} calls\n{trail}"
        );
        if held {
            assert_eq!((stored, calls), (1, outage + 2), "the control:\n{trail}");
        } else if stored != 1 {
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
/// clock read an hour ahead at the sixth failure and was set right behind it, the pause stands further ahead than a
/// pause lasts and holds nothing: the ten minutes cost the seventh, eighth and ninth failure, and the ninth
/// abandons the statement. A pause is void only while the step back is longer than the time since the failure, so
/// a clock that read two seconds ahead costs nothing: the retry wait stored beside the pause, 32 s, outlasts the
/// two seconds, and behind them the pause holds again.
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
        if stored != 1 {
            lost.push(run);
        }
    }
    assert!(
        lost.is_empty(),
        "the statement outlives ten minutes of a model at fault behind its sixth failure:\n{}",
        lost.join("\n")
    );
}
