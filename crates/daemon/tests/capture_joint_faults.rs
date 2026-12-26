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
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};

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
    /// The request behind which the queue held each of [`TYPED`] as completed, counted from the first.
    completed_by: [Option<u32>; 3],
    /// How many stored memories hold each of [`TYPED`].
    stored: [usize; 3],
    /// The first sixteen requests, each by its number, its model and the messages it showed.
    first_requests: String,
    table: String,
}

/// How the texts are typed and the daemon runs while the queue drains.
#[derive(Clone, Copy, Default)]
struct Run {
    /// The drain ahead of which each of [`TYPED`] is typed, counted from 0.
    typed_at: [u32; 3],
    /// A start of the daemon behind every so many requests.
    starts_every: Option<u32>,
    /// The drains, at least.
    drains: u32,
    /// How long the drains go on by the daemon's clock, at least.
    until_ms: i64,
    /// The models of the chain that this harness cannot reach: each request that names one ends as
    /// `provider_unavailable`, the plugins' word for a model with no credential.
    unreachable: &'static [&'static str],
    /// A model of the chain that takes every text: each request that names it is answered whole.
    takes_all: Option<&'static str>,
    /// The time from one drain to the next, where it is not the longest backoff and a second.
    pace_ms: Option<i64>,
}

/// Types [`TYPED`] in one session and drains the queue against a provider that answers each request by `end`, which
/// is given the request's number from 1 and the messages it shows: `Some(word)` ends the call with that word of the
/// contract, `None` answers it whole. A drain follows each end once the longest backoff has passed; the harness
/// offers the first message again every hour, as it does when it reads its transcript again, which is the one call
/// that lets the queue expire what waited seven days.
async fn drained_against(
    end: impl Fn(u32, &[(String, String)]) -> Option<&'static str>,
    run: Run,
) -> Cost {
    let mut daemon = start(None).await;
    let started = now();
    let (mut calls, mut shown_each, mut drained, mut offered) = (0, [0; 3], 0, started);
    let mut completed_by = [None; 3];
    let mut first_requests = String::new();
    while drained < run.drains || now() - started < run.until_ms {
        for (place, (id, text)) in TYPED.iter().enumerate() {
            if run.typed_at[place] == drained {
                offer(&daemon, id, text).await;
            }
        }
        drained += 1;
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            let shown = shown(&work);
            if calls <= 16 {
                let held: Vec<&str> = (TYPED.iter())
                    .filter(|(_, text)| shown.iter().any(|(_, held)| held == text))
                    .map(|(id, _)| *id)
                    .collect();
                first_requests.push_str(&format!("    {calls}: {} {held:?}\n", work["model"]));
            }
            for (place, (_, text)) in TYPED.iter().enumerate() {
                shown_each[place] += u32::from(shown.iter().any(|(_, held)| held == text));
            }
            let unreachable = (run.unreachable.iter()).any(|model| work["model"] == *model);
            let end = || match run.takes_all {
                Some(model) if work["model"] == model => None,
                _ => end(calls, &shown),
            };
            match unreachable.then_some("provider_unavailable").or_else(end) {
                Some(word) => report(&daemon, &work, word).await,
                None => answer(&daemon, &work, whole_answer(&work)).await,
            };
            for (message, _, _, completed, ..) in queue(&daemon) {
                let place = TYPED.iter().position(|(id, _)| *id == message).unwrap();
                if completed && completed_by[place].is_none() {
                    completed_by[place] = Some(calls);
                }
            }
            if run
                .starts_every
                .is_some_and(|every| calls.is_multiple_of(every))
            {
                daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
            }
        }
        kernel::test_clock::step(run.pace_ms.unwrap_or(PAST_THE_BACKOFF_MS));
        if now() - offered >= HOUR_MS && run.typed_at[0] < drained {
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
        completed_by,
        stored,
        first_requests,
        table,
    }
}

/// The provider's answer to a request that holds the second typed text: a status that names no window, which the
/// plugins report as `provider_unavailable`. Every other request it answers whole.
fn refuses_the_second(_: u32, shown: &[(String, String)]) -> Option<&'static str> {
    shown
        .iter()
        .any(|(_, text)| text == RULE_B)
        .then_some("provider_unavailable")
}

fn print_cost(title: &str, cost: &Cost) {
    println!(
        "{title}\n  model calls: {}; calls that showed each text: {:?}; the call that completed each text: {:?}; \
         stored memories of each text: {:?}\n  the first requests:\n{}  the queue:\n{}",
        cost.calls, cost.shown, cost.completed_by, cost.stored, cost.first_requests, cost.table
    );
}

/// Pair 1, a provider that answers by a status, well, and by a status again, with three texts queued: the status
/// stands on the second text, as a provider's refusal of one text's content does, and the texts beside it are
/// answered well whenever they are asked without it.
///
/// The control is the same refusal reported as `model_failed`, the word for a refused prompt: the batch's one
/// failure sends each text alone, the first and the third are stored by their second call, and the second is
/// paused by its third failure, the six hours of which the 52 minutes do not reach. Reported as
/// `provider_unavailable`, the refusal counts as no failure: at `1c2dcd76f` the three stay one batch, each of 24
/// drains over 52 minutes asks all three, and none is stored.
#[tokio::test]
async fn a_text_the_provider_refuses_by_a_status_holds_back_no_other_text() {
    if ran_in_a_child("a_text_the_provider_refuses_by_a_status_holds_back_no_other_text") {
        return;
    }
    let drains = Run {
        drains: 24,
        ..Run::default()
    };
    let refused_as_the_models =
        |call, shown: &[(String, String)]| refuses_the_second(call, shown).map(|_| "model_failed");
    let control = drained_against(refused_as_the_models, drains).await;
    print_cost("the refusal reported as model_failed, 24 drains:", &control);
    assert_eq!(
        (control.stored, control.shown),
        ([1, 0, 1], [2, 3, 2]),
        "the control: the texts beside the refused one are stored once, by their second call"
    );

    let held = drained_against(refuses_the_second, drains).await;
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
    let week = Run {
        until_ms: 7 * DAY_MS + 3 * HOUR_MS,
        ..Run::default()
    };
    let week = drained_against(refuses_the_second, week).await;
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

/// Pair 1 as a provider that is at fault as a whole and in turn: it answers the first request by a status, the
/// second whole, the third by a status again and the fourth whole. Two texts are typed ahead of the first request
/// and the third ahead of the third. A status on every text of a request tells nothing of any one of them, so each
/// text is stored by the first whole answer that holds it: four requests, three statements, nothing left waiting.
#[tokio::test]
async fn a_provider_that_fails_and_answers_in_turn_stores_each_text_once() {
    if ran_in_a_child("a_provider_that_fails_and_answers_in_turn_stores_each_text_once") {
        return;
    }
    let in_turn =
        |call: u32, _: &[(String, String)]| (call % 2 == 1).then_some("provider_unavailable");
    let run = Run {
        typed_at: [0, 0, 2],
        drains: 8,
        ..Run::default()
    };
    let cost = drained_against(in_turn, run).await;
    print_cost(
        "a status, a whole answer, a status and a whole answer, 8 drains:",
        &cost,
    );
    assert_eq!(
        (cost.stored, cost.calls, cost.completed_by),
        ([1, 1, 1], 4, [Some(2), Some(2), Some(4)]),
        "{}{}",
        cost.first_requests,
        cost.table
    );
}

/// The first and the third text wait through an outage of twelve calls, and the second text is typed behind it. The
/// provider then answers again, and refuses each request that holds the second text by a status. The texts that
/// waited are ones the provider takes, so the first requests behind the outage that do not hold the refused text
/// store them: two requests where each is asked alone.
#[tokio::test]
async fn a_refused_text_typed_behind_an_outage_holds_back_no_text_that_waited_through_it() {
    if ran_in_a_child(
        "a_refused_text_typed_behind_an_outage_holds_back_no_text_that_waited_through_it",
    ) {
        return;
    }
    const OUTAGE: u32 = 12;
    let behind_an_outage = |call, shown: &[(String, String)]| {
        if call <= OUTAGE {
            Some("provider_unavailable")
        } else {
            refuses_the_second(call, shown)
        }
    };
    let run = Run {
        typed_at: [0, OUTAGE, 0],
        drains: OUTAGE + 24,
        ..Run::default()
    };
    let cost = drained_against(behind_an_outage, run).await;
    print_cost(
        "an outage of twelve calls, then the refused text is typed, 24 more drains:",
        &cost,
    );
    let by = [cost.completed_by[0], cost.completed_by[2]];
    assert!(
        by.iter().all(|by| by.is_some_and(|by| by <= OUTAGE + 4)),
        "the texts that waited through the outage are stored by the fourth request behind it; they were \
         completed by the requests {by:?} of {}:\n{}",
        cost.calls,
        cost.table
    );
}

/// The three texts of pair 1 again, where the daemon is started behind every second request, as a daemon is that a
/// user starts again when memory does not come, and behind every third.
#[tokio::test]
async fn a_text_the_provider_refuses_by_a_status_holds_back_no_other_text_across_starts() {
    if ran_in_a_child(
        "a_text_the_provider_refuses_by_a_status_holds_back_no_other_text_across_starts",
    ) {
        return;
    }
    let mut held = Vec::new();
    for every in [3, 2] {
        let run = Run {
            starts_every: Some(every),
            drains: 24,
            ..Run::default()
        };
        let cost = drained_against(refuses_the_second, run).await;
        let title = format!("a start of the daemon behind every {every} requests, 24 drains:");
        print_cost(&title, &cost);
        if [cost.stored[0], cost.stored[2]] != [1, 1] {
            held.push(format!("{title} stored {:?}\n{}", cost.stored, cost.table));
        }
    }
    assert!(
        held.is_empty(),
        "the first and the third text are stored:\n{}",
        held.join("\n")
    );
}

/// One text waits through an outage of four days, in which the harness drains whenever the backoff has passed. The
/// provider then answers again, and a second text is typed that it refuses by a status. The first text is one the
/// provider takes, and it has three days left of its seven.
#[tokio::test]
async fn a_text_that_waited_through_four_days_of_outage_is_stored_when_the_provider_answers() {
    if ran_in_a_child(
        "a_text_that_waited_through_four_days_of_outage_is_stored_when_the_provider_answers",
    ) {
        return;
    }
    let outage = u32::try_from(4 * DAY_MS / PAST_THE_BACKOFF_MS).unwrap();
    let behind_an_outage = move |call, shown: &[(String, String)]| {
        if call <= outage {
            Some("provider_unavailable")
        } else {
            refuses_the_second(call, shown)
        }
    };
    let run = Run {
        typed_at: [0, outage, u32::MAX],
        until_ms: 7 * DAY_MS + 3 * HOUR_MS,
        ..Run::default()
    };
    let cost = drained_against(behind_an_outage, run).await;
    print_cost(
        &format!(
            "an outage of {outage} calls over four days, then the refused text is typed, to seven days:"
        ),
        &cost,
    );
    assert_eq!(
        cost.stored[0], 1,
        "the text that waited is stored once the provider answers; it was shown {} times in {} calls:\n{}",
        cost.shown[0], cost.calls, cost.table
    );
}

/// The three texts of pair 1 where the first request's answer is cut in its stream, a failure of the model that is
/// recorded against each of the three, and the provider refuses the second text by a status from then on. Behind
/// one recorded failure a source is asked alone, the first that is ripe: the first text is stored by its second
/// call, and the third is one the provider takes as well.
///
/// The control drains every 60 s: once the refused text's wait is longer than that, a drain falls inside it and
/// finds the third text first. With a drain behind each backoff the refused text is ripe at every one.
#[tokio::test]
async fn a_refused_text_with_one_recorded_failure_holds_back_no_text_behind_it() {
    if ran_in_a_child("a_refused_text_with_one_recorded_failure_holds_back_no_text_behind_it") {
        return;
    }
    let cut_then_refused = |call, shown: &[(String, String)]| {
        if call == 1 {
            Some("model_failed")
        } else {
            refuses_the_second(call, shown)
        }
    };
    let run = Run {
        drains: 48,
        ..Run::default()
    };
    let brisk = Run {
        pace_ms: Some(60_000),
        ..run
    };
    let control = drained_against(cut_then_refused, brisk).await;
    print_cost(
        "the first answer cut, then the second text refused by a status, 48 drains 60 s apart:",
        &control,
    );
    assert_eq!(control.stored, [1, 0, 1], "the control");
    let cost = drained_against(cut_then_refused, run).await;
    print_cost(
        "the first answer cut, then the second text refused by a status, 48 drains:",
        &cost,
    );
    assert_eq!(
        [cost.stored[0], cost.stored[2]],
        [1, 1],
        "the first and the third text are stored behind {} calls:\n{}{}",
        cost.calls,
        cost.first_requests,
        cost.table
    );
}

/// The three texts of pair 1, where the first answer that the third text gets alone is cut in its stream, one
/// recorded failure, and the model answers it whole from then on. The refused second text stands ahead of it in the
/// queue with no recorded failure. A queue that keeps the three in one batch never asks the third alone, so this run
/// is for a queue that does.
#[tokio::test]
async fn a_text_with_one_cut_answer_is_asked_again_behind_a_refused_text() {
    if ran_in_a_child("a_text_with_one_cut_answer_is_asked_again_behind_a_refused_text") {
        return;
    }
    let cut = std::cell::Cell::new(false);
    let third_cut_once = |call, shown: &[(String, String)]| {
        let alone = matches!(shown, [(_, text)] if text == RULE_C);
        if alone && !cut.replace(true) {
            Some("model_failed")
        } else {
            refuses_the_second(call, shown)
        }
    };
    let run = Run {
        drains: 48,
        ..Run::default()
    };
    let cost = drained_against(third_cut_once, run).await;
    print_cost(
        "the second text refused by a status, the third's first answer alone cut, 48 drains:",
        &cost,
    );
    assert_eq!(
        [cost.stored[0], cost.stored[2]],
        [1, 1],
        "the first and the third text are stored behind {} calls:\n{}{}",
        cost.calls,
        cost.first_requests,
        cost.table
    );
}

const SECOND_MODEL: &str = "test/second";
/// A user's file that names a second model for the summarizer chain.
const TWO_MODELS: &str =
    r#"{"history_summarizer": {"model": "test/model", "fallback_models": ["test/second"]}}"#;

/// The texts of pair 1 under a chain of two models, the second of which this harness cannot reach: it has no
/// credential for it, which the plugins report as `provider_unavailable`. The first model refuses the second text
/// by a status and answers every other request whole. The first text, and the third where it is typed, are ones
/// the first model takes. The run with two texts is the one in which a rule that passes to the next model behind
/// each end with no answer, and asks the text with the fewest dispatches first, sends the first text to the second
/// model at each of its turns.
#[tokio::test]
async fn a_model_of_the_chain_that_cannot_be_reached_holds_back_no_text_the_first_model_takes() {
    if ran_in_a_child_under(
        "a_model_of_the_chain_that_cannot_be_reached_holds_back_no_text_the_first_model_takes",
        TWO_MODELS,
    ) {
        return;
    }
    let mut held = Vec::new();
    for (texts, typed_at, pace_ms) in [
        (3, [0, 0, 0], None),
        (2, [0, 0, u32::MAX], None),
        (2, [0, 0, u32::MAX], Some(20_000)),
    ] {
        let run = Run {
            typed_at,
            drains: 48,
            unreachable: &[SECOND_MODEL],
            pace_ms,
            ..Run::default()
        };
        let cost = drained_against(refuses_the_second, run).await;
        let pace = pace_ms.map_or(String::new(), |pace| format!(" {} s apart", pace / 1000));
        let title = format!(
            "a chain of two models, the second out of reach, {texts} texts, 48 drains{pace}:"
        );
        print_cost(&title, &cost);
        if cost.stored[0] != 1 || (texts == 3 && cost.stored[2] != 1) {
            held.push(format!(
                "{title} stored {:?} behind {} calls\n{}{}",
                cost.stored, cost.calls, cost.first_requests, cost.table
            ));
        }
    }
    assert!(
        held.is_empty(),
        "each text the first model takes is stored:\n{}",
        held.join("\n")
    );
}

/// The same two texts under a chain of two models, the second of which takes every text, as a model of another
/// provider does that has no such refusal: the text that the first model refuses is one the chain can store.
#[tokio::test]
async fn a_second_model_that_takes_every_text_stores_the_one_the_first_refuses() {
    if ran_in_a_child_under(
        "a_second_model_that_takes_every_text_stores_the_one_the_first_refuses",
        TWO_MODELS,
    ) {
        return;
    }
    let run = Run {
        typed_at: [0, 0, u32::MAX],
        drains: 24,
        takes_all: Some(SECOND_MODEL),
        ..Run::default()
    };
    let cost = drained_against(refuses_the_second, run).await;
    print_cost(
        "a chain of two models, the second takes every text, 2 texts, 24 drains:",
        &cost,
    );
    assert_eq!(
        [cost.stored[0], cost.stored[1]],
        [1, 1],
        "both texts are stored behind {} calls:\n{}{}",
        cost.calls,
        cost.first_requests,
        cost.table
    );
}

/// One text under a chain of two models, the second of which this harness cannot reach. The first model's first
/// answer is cut in its stream, one recorded failure, and it answers whole from then on. A source with one recorded
/// failure is asked of the chain's second model.
#[tokio::test]
async fn a_statement_behind_one_cut_answer_reaches_a_model_that_answers() {
    if ran_in_a_child_under(
        "a_statement_behind_one_cut_answer_reaches_a_model_that_answers",
        TWO_MODELS,
    ) {
        return;
    }
    let cut_once = |call, _: &[(String, String)]| (call == 1).then_some("model_failed");
    let run = Run {
        typed_at: [0, u32::MAX, u32::MAX],
        drains: 48,
        unreachable: &[SECOND_MODEL],
        ..Run::default()
    };
    let cost = drained_against(cut_once, run).await;
    print_cost(
        "one text, its first answer cut, a chain of two models with the second out of reach, 48 drains:",
        &cost,
    );
    assert_eq!(
        cost.stored[0], 1,
        "the statement is stored by a model that answers; {} calls:\n{}{}",
        cost.calls, cost.first_requests, cost.table
    );
}

const THIRD_MODEL: &str = "test/third";
/// A user's file that names a second and a third model for the summarizer chain.
const THREE_MODELS: &str = r#"{"history_summarizer": {"model": "test/model",
    "fallback_models": ["test/second", "test/third"]}}"#;

/// The two texts under a chain of three models, of which this harness reaches the first alone.
#[tokio::test]
async fn two_models_of_a_chain_of_three_that_cannot_be_reached_hold_back_no_text_the_first_takes() {
    if ran_in_a_child_under(
        "two_models_of_a_chain_of_three_that_cannot_be_reached_hold_back_no_text_the_first_takes",
        THREE_MODELS,
    ) {
        return;
    }
    let run = Run {
        typed_at: [0, 0, u32::MAX],
        drains: 48,
        unreachable: &[SECOND_MODEL, THIRD_MODEL],
        ..Run::default()
    };
    let cost = drained_against(refuses_the_second, run).await;
    print_cost(
        "a chain of three models, two out of reach, 2 texts, 48 drains:",
        &cost,
    );
    assert_eq!(
        cost.stored[0], 1,
        "the text the first model takes is stored behind {} calls:\n{}{}",
        cost.calls, cost.first_requests, cost.table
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

/// The end of a call that the harness never reports: its process ended, and the daemon was started while the call
/// was out.
const UNREPORTED: &str = "no word";

/// A statement is stored, and the user types a correction of it in Pi. `outage` calls for the correction's
/// extraction end as `word`, a call that reached no provider, one the harness cancelled or one it never reported, each behind the backoff
/// of the one before. The next call is answered: the model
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
/// during its call does, spend the same, and so do eight that it never reported.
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
        (8, UNREPORTED, false),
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
/// and set right again. The model stays at fault for ten more minutes, in which the harness drains every `pace_ms`,
/// and answers whole from then on: the harness drains once more at once and once more behind the pause of six
/// hours.
///
/// Returns how many stored memories hold the statement, the calls of the model, and the queue's trail.
async fn a_sixth_failure_under_a_clock(ahead_ms: i64, pace_ms: i64) -> (usize, u32, String) {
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
    for _ in 0..(10 * MINUTE_MS / pace_ms) {
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            at_fault += 1;
            report(&daemon, &work, "model_failed").await;
        }
        kernel::test_clock::step(pace_ms);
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
    let (stored, calls, trail) = a_sixth_failure_under_a_clock(0, PAST_THE_BACKOFF_MS).await;
    println!("a clock that does not move: stored {stored} times behind {calls} calls\n{trail}");
    assert_eq!((stored, calls), (1, 7), "the control:\n{trail}");

    let mut lost = Vec::new();
    for ahead_ms in [HOUR_MS, 2_000] {
        let (stored, calls, trail) =
            a_sixth_failure_under_a_clock(ahead_ms, PAST_THE_BACKOFF_MS).await;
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

/// The edge of the same loss, with a harness that drains every eight seconds, so each call comes as its wait ends:
/// the seventh failure at once where the step back is longer than the 96 s that the stored wait of 32 s leaves of
/// 128 s, the eighth 64 s behind it, the ninth 128 s behind that. A step back of 128 s and one of 192 s end before
/// the ninth call is due, and the pause holds again from there; one of 256 s outlasts it.
#[tokio::test]
async fn a_step_back_of_some_minutes_behind_a_sixth_failure_abandons_no_statement() {
    if ran_in_a_child("a_step_back_of_some_minutes_behind_a_sixth_failure_abandons_no_statement") {
        return;
    }
    let mut lost = Vec::new();
    for ahead_s in [128, 192, 256] {
        let (stored, calls, trail) = a_sixth_failure_under_a_clock(ahead_s * 1000, 8_000).await;
        let run = format!(
            "a clock {ahead_s} s ahead at the sixth failure, drains 8 s apart: stored {stored} times behind {calls} \
             calls\n{trail}"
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

/// Writes the project's own configuration file and opens the Pi session's route again in the place of the one it
/// had, as the host opens one: the route's memory switch is read at its open.
async fn reopen_with(daemon: &KernelDaemon, config: &str) {
    let directory = daemon.project().join(".eidnara");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("eidnara.jsonc"), config).unwrap();
    let identity = route_identity(daemon.project(), "pi", SESSION);
    assert!(matches!(
        daemon.handler().bind(PI, identity).await,
        BindOutcome::Accept
    ));
}

const MEMORY_OFF: &str = r#"{"memory": {"enabled": false}}"#;
const MEMORY_ON: &str = "{}";

/// Pair 3, memory switched off on the route and on again while sources of that session wait. Two statements are
/// typed, the first with two recorded failures behind it, and their call is out when the user turns memory off and
/// the session's route opens again. The answer of that call arrives on the route with memory off. A third statement
/// is typed while memory is off, and the harness asks for work. Then memory is turned on, the route opens again,
/// and the queue drains against a model that answers whole; the harness offers the third statement once more, as
/// it does when it reads its transcript again.
///
/// What the switch is held to here: with memory off nothing is stored, queued or sent to the model; what was queued
/// before waits with its counts and is stored once when memory is on again; the statement typed while memory was off
/// is stored only once the harness offers it again.
#[tokio::test]
async fn statements_that_wait_through_memory_off_are_stored_once_when_it_is_on_again() {
    if ran_in_a_child("statements_that_wait_through_memory_off_are_stored_once_when_it_is_on_again")
    {
        return;
    }
    let daemon = start(None).await;
    offer(&daemon, "typed-a", RULE_A).await;
    let mut calls = 0;
    for _ in 0..2 {
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "{work}");
        calls += 1;
        report(&daemon, &work, "model_failed").await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    offer(&daemon, "typed-b", RULE_B).await;
    let out = next(&daemon).await;
    assert_eq!(out["state"], "work", "{out}");
    calls += 1;
    println!("a call is out for {:?}:\n{}", shown(&out), table(&daemon));

    reopen_with(&daemon, MEMORY_OFF).await;
    let late = answer(&daemon, &out, whole_answer(&out)).await;
    let typed_off = offer_on(&daemon, (PI, SESSION), "typed-c", RULE_C).await;
    let asked = next(&daemon).await;
    println!(
        "memory off: the late answer is {}, the typed statement {}, the ask for work {}:\n{}",
        late["state"],
        typed_off["state"],
        asked["state"],
        table(&daemon)
    );
    assert_eq!(
        (&late["state"], &typed_off["state"], &asked["state"]),
        (&json!("disabled"), &json!("disabled"), &json!("disabled")),
        "a route with memory off stores, queues and offers nothing"
    );
    assert!(
        memories(&daemon).await.is_empty(),
        "nothing is stored while memory is off"
    );

    kernel::test_clock::step(HOUR_MS);
    reopen_with(&daemon, MEMORY_ON).await;
    for _ in 0..6 {
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            let settled = answer(&daemon, &work, whole_answer(&work)).await;
            assert_eq!(settled["state"], "processed", "{settled}");
        }
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    let stored = [
        stored_of(&daemon, RULE_A).await,
        stored_of(&daemon, RULE_B).await,
        stored_of(&daemon, RULE_C).await,
    ];
    println!(
        "memory on again: stored {stored:?} behind {calls} calls:\n{}",
        table(&daemon)
    );
    assert_eq!(
        stored,
        [1, 1, 0],
        "what waited is stored once; what was typed with memory off is not queued"
    );

    offer(&daemon, "typed-c", RULE_C).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    calls += 1;
    answer(&daemon, &work, whole_answer(&work)).await;
    let again = stored_of(&daemon, RULE_C).await;
    println!(
        "the third statement offered again: stored {again} times, {calls} calls in all:\n{}",
        table(&daemon)
    );
    assert_eq!(again, 1);
    daemon.shutdown().await;
}

/// A statement waits in its backoff behind one call that reached no provider. The clock is then set eight days
/// ahead, as a host's is that came up with a wrong date, and stays there for 65 minutes, in which the user types two
/// more messages, one at each end. It is then set right, and the model answers whole.
///
/// The queue expires a source that waited seven days by the clock of an enqueue, and takes a step of the clock of
/// more than two hours between two prunes for a moved clock and not for time. The second message here comes 65
/// minutes behind the first, a step the clock can have run.
#[tokio::test]
async fn a_clock_that_is_eight_days_ahead_for_an_hour_expires_no_waiting_statement() {
    if ran_in_a_child("a_clock_that_is_eight_days_ahead_for_an_hour_expires_no_waiting_statement") {
        return;
    }
    let daemon = start(None).await;
    offer(&daemon, "typed-a", RULE_A).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    report(&daemon, &work, "provider_unavailable").await;
    let mut trail = format!("  in its backoff:\n{}", table(&daemon));

    let ahead = 8 * DAY_MS;
    kernel::test_clock::step(ahead);
    offer(&daemon, "typed-b", RULE_B).await;
    trail.push_str(&format!(
        "  eight days ahead, a message typed:\n{}",
        table(&daemon)
    ));
    kernel::test_clock::step(65 * MINUTE_MS);
    offer(&daemon, "typed-c", RULE_C).await;
    trail.push_str(&format!(
        "  65 minutes on, a message typed:\n{}",
        table(&daemon)
    ));
    kernel::test_clock::step(-ahead - 65 * MINUTE_MS);

    let mut calls = 1;
    for _ in 0..4 {
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            answer(&daemon, &work, whole_answer(&work)).await;
        }
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    trail.push_str(&format!(
        "  the clock right again, the model answers:\n{}",
        table(&daemon)
    ));
    let stored = [
        stored_of(&daemon, RULE_A).await,
        stored_of(&daemon, RULE_B).await,
        stored_of(&daemon, RULE_C).await,
    ];
    daemon.shutdown().await;
    println!("stored {stored:?} behind {calls} calls\n{trail}");
    assert_eq!(
        stored,
        [1, 1, 1],
        "each statement is stored once the clock is right and the model answers; {calls} calls:\n{trail}"
    );
}

/// A statement is stored, and the user types a correction of it. `cut` answers for the correction are cut in their
/// stream, each behind the backoff of the one before, and the model then answers whole: it names the stored
/// statement as the one the correction replaces wherever the request shows it that statement.
///
/// Returns how many stored memories hold the first statement and the correction, how many rows that a next
/// session is given unasked hold each, and whether the answered request showed the model the first statement.
async fn a_correction_behind_cut_answers(cut: u32) -> ([usize; 2], [usize; 2], bool) {
    let daemon = start(None).await;
    offer(&daemon, "typed-1", FIRST).await;
    let stored = extract_on(&daemon, (PI, SESSION), |_, _| json!({})).await;
    assert_eq!(stored["state"], "processed", "{stored}");
    offer(&daemon, "typed-2", CORRECTION).await;
    for _ in 0..cut {
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "{work}");
        report(&daemon, &work, "model_failed").await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let offered = prompt["existing_memories"].to_string().contains(FIRST);
    let links = |text: &str, existing: &Value| {
        if offered {
            replaces_the_first(text, existing)
        } else {
            json!({})
        }
    };
    let settled = answer(&daemon, &work, answer_with(&work, links)).await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let stored = [
        stored_of(&daemon, FIRST).await,
        stored_of(&daemon, CORRECTION).await,
    ];
    let given = daemon.read("auto_inject", None, None).await;
    let delivered = [FIRST, CORRECTION].map(|statement| {
        let stated = format!("User stated: {statement}");
        (given["rows"].as_array().unwrap().iter())
            .filter(|row| row["object"]["domain_id"] == "memory")
            .filter(|row| row["decision"]["payload"]["summary"] == stated.as_str())
            .count()
    });
    daemon.shutdown().await;
    (stored, delivered, offered)
}

/// Pair 4 from the model's side: a correction of an earlier text whose first answers the model cut. Behind none and
/// behind one cut answer the request shows the model the stored statement, the model names it as replaced, and the
/// correction takes its place. Behind two the stored rows leave the request, so no answer can name the statement.
#[tokio::test]
async fn a_correction_behind_two_cut_answers_takes_the_place_of_the_statement_it_corrects() {
    if ran_in_a_child(
        "a_correction_behind_two_cut_answers_takes_the_place_of_the_statement_it_corrects",
    ) {
        return;
    }
    let mut kept = Vec::new();
    for cut in 0..=2 {
        let (stored, delivered, offered) = a_correction_behind_cut_answers(cut).await;
        println!(
            "{cut} cut answers: the request shows the stored statement: {offered}; stored memories of the \
             statement and of its correction: {stored:?}; given to the next session unasked: {delivered:?}"
        );
        if stored != [0, 1] || delivered != [0, 1] {
            kept.push(format!(
                "behind {cut} cut answers stored {stored:?}, delivered {delivered:?}, the statement shown: \
                 {offered}"
            ));
        }
    }
    assert!(
        kept.is_empty(),
        "the correction is stored and the statement it corrects is not: {}",
        kept.join("; ")
    );
}

/// Thirty-two short statements wait through an outage of `outage` requests, each behind the backoff of the one
/// before, and the provider then answers every request whole. The queue's window holds 32 sources, so one request
/// can hold them all.
///
/// Returns the requests behind the outage that it took to store all 32, and how many texts each of them showed.
async fn requests_behind_an_outage(outage: u32) -> (usize, Vec<usize>) {
    let daemon = start(None).await;
    let statements: Vec<String> = (1..=32)
        .map(|number| format!("Rule {number}: keep module {number} free of global state."))
        .collect();
    for (number, statement) in statements.iter().enumerate() {
        offer(&daemon, &format!("typed-{number}"), statement).await;
    }
    for _ in 0..outage {
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "{work}");
        report(&daemon, &work, "provider_unavailable").await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    let mut sizes = Vec::new();
    // One flush of the harness: it asks for work until the daemon has none.
    loop {
        let work = next(&daemon).await;
        if work["state"] != "work" {
            break;
        }
        sizes.push(shown(&work).len());
        let settled = answer(&daemon, &work, whole_answer(&work)).await;
        assert_eq!(settled["state"], "processed", "{settled}");
        assert!(sizes.len() <= 64, "the flush ends: {sizes:?}");
    }
    let stored = memories(&daemon).await.len();
    daemon.shutdown().await;
    assert_eq!(
        stored, 32,
        "each statement is stored behind the outage: {sizes:?}"
    );
    (sizes.len(), sizes)
}

/// What an outage costs once it is over. With no outage one request holds the 32 statements. A queue that asks for
/// less behind each end with no answer starts small, and an answer can let it ask for more again: twice as much each
/// time takes six requests from one statement to 32.
#[tokio::test]
async fn thirty_two_statements_behind_an_outage_cost_six_requests_at_the_most() {
    if ran_in_a_child("thirty_two_statements_behind_an_outage_cost_six_requests_at_the_most") {
        return;
    }
    let mut costly = Vec::new();
    for outage in [0, 2, 4, 12, 100] {
        let (requests, sizes) = requests_behind_an_outage(outage).await;
        println!(
            "behind {outage} requests with no answer: {requests} requests of {sizes:?} statements"
        );
        if requests > 6 {
            costly.push(format!("behind {outage}: {requests} requests of {sizes:?}"));
        }
    }
    assert!(
        costly.is_empty(),
        "the 32 statements are stored in six requests at the most: {}",
        costly.join("; ")
    );
}

/// The other direction of the clock: the host comes up eight days behind, as one without a clock of its own or a
/// guest restored from a snapshot does, and the user types a statement, whose call reaches no provider. The clock is
/// then set right, and where `restarts` holds the daemon is started again at that moment, as a host is that starts
/// anew behind its time service. The user types a message at once and another 65 minutes later, and the model
/// answers whole from then on.
///
/// Returns how many stored memories hold each of the three statements, the calls of the model, and the queue's trail.
async fn typed_under_a_clock_eight_days_behind(restarts: bool) -> ([usize; 3], u32, String) {
    let behind = 8 * DAY_MS;
    kernel::test_clock::step(-behind);
    let mut daemon = start(None).await;
    offer(&daemon, "typed-a", RULE_A).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    report(&daemon, &work, "provider_unavailable").await;
    let mut trail = format!(
        "  typed eight days behind, in its backoff:\n{}",
        table(&daemon)
    );

    kernel::test_clock::step(behind);
    if restarts {
        daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
    }
    offer(&daemon, "typed-b", RULE_B).await;
    trail.push_str(&format!(
        "  the clock right, a message typed:\n{}",
        table(&daemon)
    ));
    kernel::test_clock::step(65 * MINUTE_MS);
    offer(&daemon, "typed-c", RULE_C).await;
    trail.push_str(&format!(
        "  65 minutes on, a message typed:\n{}",
        table(&daemon)
    ));

    let mut calls = 1;
    for _ in 0..4 {
        let work = next(&daemon).await;
        if work["state"] == "work" {
            calls += 1;
            answer(&daemon, &work, whole_answer(&work)).await;
        }
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    trail.push_str(&format!("  the model answers:\n{}", table(&daemon)));
    let stored = [
        stored_of(&daemon, RULE_A).await,
        stored_of(&daemon, RULE_B).await,
        stored_of(&daemon, RULE_C).await,
    ];
    daemon.shutdown().await;
    (stored, calls, trail)
}

/// The statement was typed 65 minutes before the prune that reads its seven days. Where the daemon runs through the
/// correction, the prune ahead of that one saw a step of eight days and expired nothing; where it was started
/// again, no prune of this daemon saw the step at all, and the statement's stamp is all that is left of it.
#[tokio::test]
async fn a_statement_typed_under_a_clock_eight_days_behind_outlives_the_clock_set_right() {
    if ran_in_a_child(
        "a_statement_typed_under_a_clock_eight_days_behind_outlives_the_clock_set_right",
    ) {
        return;
    }
    let mut lost = Vec::new();
    for restarts in [false, true] {
        let (stored, calls, trail) = typed_under_a_clock_eight_days_behind(restarts).await;
        let run = format!(
            "the daemon started again at the correction: {restarts}; stored {stored:?} behind {calls} calls\n{trail}"
        );
        println!("{run}");
        if stored != [1, 1, 1] {
            lost.push(run);
        }
    }
    assert!(
        lost.is_empty(),
        "each statement is stored once the model answers:\n{}",
        lost.join("\n")
    );
}

/// Names the offered memory that holds [`CORRECTION`] as the one replaced.
fn replaces_the_correction(_: &str, offered: &Value) -> Value {
    let correction = offered
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["content"].as_str().unwrap().contains(CORRECTION))
        .unwrap_or_else(|| panic!("the correction is offered: {offered}"));
    json!({"replaces": correction["id"]})
}

/// Pair 4 in the order of #1678, which left the default branch again on 26 December: the call for a statement
/// reaches no provider, and while the statement waits in its backoff the user types its correction, which is
/// extracted and stored first. The late answer for the first statement names the correction as the statement it
/// replaces, as a model does for a message that contradicts a stored statement. The clock set back a minute keeps
/// the first statement in its backoff of one second however slow the host is.
#[tokio::test]
async fn a_correction_outlives_the_late_extraction_of_the_statement_it_corrects() {
    if ran_in_a_child("a_correction_outlives_the_late_extraction_of_the_statement_it_corrects") {
        return;
    }
    let daemon = start(None).await;
    offer(&daemon, "typed-1", FIRST).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    report(&daemon, &work, "provider_unavailable").await;

    offer(&daemon, "typed-2", CORRECTION).await;
    kernel::test_clock::step(-MINUTE_MS);
    let work = next(&daemon).await;
    assert_eq!(
        shown(&work).len(),
        1,
        "the correction alone is ripe: {work}"
    );
    answer(&daemon, &work, whole_answer(&work)).await;
    assert_eq!(stored_of(&daemon, CORRECTION).await, 1);

    kernel::test_clock::step(MINUTE_MS + PAST_THE_BACKOFF_MS);
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let settled = answer(&daemon, &work, answer_with(&work, replaces_the_correction)).await;
    let stored = [
        stored_of(&daemon, FIRST).await,
        stored_of(&daemon, CORRECTION).await,
    ];
    println!(
        "the late answer is {}; stored memories of the first statement and of its correction: {stored:?}\n{}",
        settled["state"],
        table(&daemon)
    );
    daemon.shutdown().await;
    assert_eq!(
        stored[1], 1,
        "the correction is served behind the late extraction of the statement it corrects; stored {stored:?}"
    );
}
