//! The capture queue of a daemon whose wall clock steps while it runs.
//!
//! The clock steps through `kernel::test_clock`, which every clock reading of the capture queue adds, while
//! monotonic time keeps its pace. The step is process-wide, and the summarizer's model is a setting of the user
//! tier alone, so the daemon runs in a child of this test binary with a configuration home of its own.

#![cfg(unix)]

mod support;

use std::time::Duration;

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::route_identity;
use daemon::kernel_routes::KernelState;
use daemon::memory_reviewer::lifecycle::sweep_and_sample;
use daemon::{Handler, dev_descriptor_at};
use host_runtime::{BindOutcome, CompositeComponent as _, HostInit, PrimaryComponent, RouteHandle};
use memory_store::MemoryStore;
use serde_json::json;
use storage::StorageBackend;
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};
use tokio::time::Instant;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;
/// How long the test waits for the answer that offers the turn again.
const ASKED_FOR: Duration = Duration::from_secs(8);
/// Longer than the one second for which the queue holds a turn behind its first failed dispatch: what the test
/// lets pass before it asks whether the clock it set back holds the turn.
const PAST_THE_FIRST_WAIT: Duration = Duration::from_millis(1_500);

/// Queues one turn, issues its extraction and answers that the provider could not be reached, the answer with the
/// clock `ahead_ms` ahead of the host's. Sets the clock a minute behind that, where the turn is `pending` also
/// once its one second has run. Then puts the clock right and asks for the queue's next work, which is the turn
/// again at the first ask, answered before [`ASKED_FOR`] has passed.
async fn a_failed_dispatch_is_offered_again(ahead_ms: i64) {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let next =
        json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});

    let queued = daemon
        .call(
            json!({"method": "memory.capture", "session_id": SESSION, "messages": [
                {"id": "typed-rule", "role": "user", "text": "Always run the linter before a commit."},
            ]}),
        )
        .await;
    assert_eq!(queued["jobs"].as_array().map(Vec::len), Some(1), "{queued}");
    let work = daemon.call(next.clone()).await;
    assert_eq!(work["state"], "work", "{work}");
    kernel::test_clock::step(ahead_ms);
    let failed = daemon
        .call(json!({
            "method": "memory.capture.submit",
            "session_id": SESSION,
            "lease": work["lease"],
            "error": "provider_unavailable",
        }))
        .await;
    assert_eq!(failed["state"], "pending", "{failed}");
    // The stored deadline stands a second ahead of the clock at the failure, so a minute behind that clock it
    // holds the turn, also once that second has run: the minute is in the wait too. With no deadline stored, or
    // one by another clock, the turn is offered here. So it is where the steps of this clock reach no stamp of
    // the queue: both rows of the test would then run under one clock.
    kernel::test_clock::step(-MINUTE_MS);
    tokio::time::sleep(PAST_THE_FIRST_WAIT).await;
    let held = daemon.call(next.clone()).await;
    assert_eq!(held["state"], "pending", "{held}");
    kernel::test_clock::step(MINUTE_MS - ahead_ms);

    // The clock is right again and the turn's second has run, so the first ask is answered with the turn: in the
    // control because its wait is over, and an hour ahead because the stamp stands further ahead than a dispatch
    // stores. Were the first wait as long as `PAST_THE_FIRST_WAIT`, the control would answer `pending` here, and
    // the check above could not tell a clock that steps from one that does not.
    let asked = Instant::now();
    let answer = tokio::time::timeout(ASKED_FOR, daemon.call(next.clone())).await;
    // An answer that is ready past the deadline still ends the call, so the clock is read behind it.
    let (Ok(answer), true) = (answer, asked.elapsed() <= ASKED_FOR) else {
        panic!("no answer within {ASKED_FOR:?} of a failure {ahead_ms} ms ahead");
    };
    assert_eq!(
        answer["state"], "work",
        "behind a failure {ahead_ms} ms ahead: {answer}"
    );
    daemon.shutdown().await;
}

/// The clock reads an hour ahead when the provider fails a turn's extraction, and is put right before the retry:
/// a time service's correction of a clock that started wrong. The control is the same failure under a clock that
/// does not move.
#[tokio::test]
async fn a_failed_dispatch_is_offered_again_within_seconds_where_the_clock_was_set_back_an_hour() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_CHILD";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(
                a_failed_dispatch_is_offered_again_within_seconds_where_the_clock_was_set_back_an_hour
            ),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    a_failed_dispatch_is_offered_again(0).await;
    a_failed_dispatch_is_offered_again(HOUR_MS).await;
}

/// Three extractions of one message end with no answer while the daemon has answered for no other, so the message rests
/// for half an hour, and the next answer for another message ends that rest. Here the clock stands six hours ahead at
/// the third end and is set right behind it. A claim sets the end of the rest to six hours from its own clock, and the
/// message still rests. The answer for the other message ends the rest all the same.
#[tokio::test]
async fn an_answer_ends_a_rest_whose_end_a_claim_has_set() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_REST_CHILD";
    const PAST_THE_BACKOFF_MS: i64 = 129_000;
    const RESTS: &str = "The service listens on port 8080.";
    const BESIDE: &str = "Always run the linter before a commit.";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(an_answer_ends_a_rest_whose_end_a_claim_has_set),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let queue = async |id: &str, text: &str| {
        let messages = json!([{"id": id, "role": "user", "text": text}]);
        let queued = daemon
            .call(json!({"method": "memory.capture", "session_id": SESSION, "messages": messages}))
            .await;
        assert_eq!(queued["jobs"].as_array().map(Vec::len), Some(1), "{queued}");
    };
    let next = async || {
        let next = json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});
        daemon.call(next).await
    };
    // The one message that `work` asks the model for.
    let asked = |work: &serde_json::Value| {
        let prompt: serde_json::Value =
            serde_json::from_str(work["prompt"].as_str().expect("the claim issues work")).unwrap();
        assert_eq!(prompt["messages"].as_array().map(Vec::len), Some(1));
        prompt["messages"][0].clone()
    };

    queue("rests", RESTS).await;
    for ahead_ms in [0, 0, 6 * HOUR_MS] {
        let work = next().await;
        assert_eq!(asked(&work)["text"], RESTS);
        kernel::test_clock::step(ahead_ms);
        let ended = json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "error": "provider_unavailable"});
        assert_eq!(daemon.call(ended).await["state"], "pending");
        kernel::test_clock::step(PAST_THE_BACKOFF_MS - ahead_ms);
    }
    let pause_ends_at = || -> i64 {
        let store = daemon.memory_store().unwrap();
        store
            .with_conn_for_test(|conn| {
                let sql =
                    "SELECT paused_until_ms FROM memory_capture_jobs WHERE message_id='rests'";
                conn.query_row(sql, [], |row| row.get(0))
            })
            .unwrap()
    };
    let stored = pause_ends_at();
    assert_eq!(next().await["state"], "pending", "the message rests");
    assert!(pause_ends_at() < stored, "the claim has set the rest's end");

    queue("beside", BESIDE).await;
    let work = next().await;
    let beside = asked(&work);
    assert_eq!(beside["text"], BESIDE);
    let output = json!({"version": 1, "decisions": [{"message_id": beside["id"], "memories": []}]});
    let answered = json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
        "model": work["model"], "output": output.to_string()});
    assert_eq!(daemon.call(answered).await["state"], "processed");
    assert_eq!(asked(&next().await)["text"], RESTS);
    daemon.shutdown().await;
}

/// Runs one maintenance pass over `store` by the stepped clock, beside the daemon's own.
fn pass(store: &MemoryStore) {
    let wall = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let now_ms = i64::try_from(wall.as_millis()).unwrap() + kernel::wall_clock_step_ms();
    sweep_and_sample(store, None, now_ms, None, &|| false).unwrap();
}

/// The id of each message, the error it ended with, and whether its text still stands.
fn rows(store: &MemoryStore) -> Vec<(String, Option<String>, bool)> {
    store
        .with_conn_for_test(|conn| {
            conn.prepare(
                "SELECT message_id,last_error,text<>'' FROM memory_capture_jobs ORDER BY rowid",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect()
        })
        .unwrap()
}

fn expired(id: &str) -> (String, Option<String>, bool) {
    (id.to_owned(), Some("source_expired".to_owned()), false)
}

/// Hands in one message under `id`, and answers the daemon's word on it.
async fn capture(daemon: &KernelDaemon, id: &str) -> serde_json::Value {
    let messages =
        json!([{"id": id, "role": "user", "text": format!("Run the linter before {id}.")}]);
    let answer = daemon
        .call(json!({"method": "memory.capture", "session_id": SESSION, "messages": messages}))
        .await;
    answer["state"].clone()
}

/// The user turns capture off in an open session while one message has waited 31 days and one eight. The pass ends the
/// first. A harness asks for work each half hour for two hours and is turned away by the file, and such calls hold nothing to
/// the seven days. The one call behind a yes does so an hour later.
#[tokio::test]
async fn while_the_users_file_says_no_a_pass_holds_what_waits_to_its_30_days() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_NO_CHILD";
    const YES: &str = r#"{"history_summarizer": {"model": "test/model"}}"#;
    const NO: &str =
        r#"{"history_summarizer": {"model": "test/model"}, "memory": {"auto_capture": false}}"#;
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(while_the_users_file_says_no_a_pass_holds_what_waits_to_its_30_days),
            CHILD,
            YES,
        );
        return;
    }
    let config_home = std::path::PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap());
    let user_file = config_home.join("eidnara/eidnara.jsonc");
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let store = daemon.memory_store().unwrap();
    let next = async || {
        let next = json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});
        daemon.call(next).await
    };

    assert_eq!(capture(&daemon, "the 31 days").await, "accepted");
    kernel::test_clock::step(23 * DAY_MS);
    assert_eq!(capture(&daemon, "the 8 days").await, "accepted");
    kernel::test_clock::step(8 * DAY_MS);

    std::fs::write(&user_file, NO).unwrap();
    assert_eq!(capture(&daemon, "the no").await, "disabled");
    for half_hours in 0..=4 {
        if half_hours > 0 {
            kernel::test_clock::step(HOUR_MS / 2);
        }
        assert_eq!(next().await["state"], "disabled");
        pass(&store);
    }
    let waits = ("the 8 days".to_owned(), None, true);
    assert_eq!(rows(&store), [expired("the 31 days"), waits]);

    std::fs::write(&user_file, YES).unwrap();
    assert_eq!(next().await["state"], "work");
    kernel::test_clock::step(HOUR_MS);
    pass(&store);
    assert_eq!(rows(&store), ["the 31 days", "the 8 days"].map(expired));
    daemon.shutdown().await;
}

/// Under an archive every request for work is turned away ahead of the queue, so none holds what waits to the seven days:
/// one message that was queued ahead of the archive, and one queued behind the next start, ahead of the Kernel store's
/// open, wait on at eight days and end at their 30. The clock steps an hour at a time where a pass runs. Rejects an
/// archive under which a request still counts as an ask of the queue, one that ends what waits, and one that keeps it.
#[tokio::test]
async fn under_an_archive_what_waits_expires_at_its_30_days_and_not_ahead() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_ARCHIVE_CHILD";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(under_an_archive_what_waits_expires_at_its_30_days_and_not_ahead),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    assert_eq!(capture(&daemon, "the archive").await, "accepted");
    let archive = json!({"op": "archive_project", "operator_id": "operator-1", "archived": true});
    let archived = daemon.commit("archive", vec![archive]).await;
    assert_eq!(archived["archive"]["state"], "archived", "{archived}");
    let data = daemon.shutdown_keeping_data().await;

    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    let StorageBackend::Sqlite { path } = &descriptor.backend else {
        panic!("the test's descriptor is SQLite's");
    };
    let kernel_root = std::path::Path::new(path).parent().unwrap().join("kernel");
    let held = kernel::KernelStore::open(&kernel_root).unwrap();
    let handler = Handler::new();
    handler.disable_background_samplers_for_test();
    let init = HostInit {
        host_capabilities: Vec::new(),
        storage: Some(serde_json::to_value(&descriptor).unwrap()),
    };
    PrimaryComponent::initialize(&handler, init).await.unwrap();
    PrimaryComponent::activate(&handler).await.unwrap();
    let route = RouteHandle {
        channel: 7,
        epoch: 1,
    };
    let identity = route_identity(&data.path().join("project"), "pi", SESSION);
    let bound = handler.bind(route, identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    let until = Instant::now() + Duration::from_secs(20);
    let wait = async |ready: &dyn Fn() -> bool| {
        while !ready() {
            assert!(Instant::now() < until, "the stores open");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    let state = async |request: serde_json::Value| {
        let outcome = handler.dispatch_value_for_test(route, request).await;
        let PreparedOutcome::Response(output) = outcome else {
            panic!("the request is answered");
        };
        output.json_for_test().unwrap()["state"].clone()
    };
    wait(&|| handler.memory_store_for_test().is_some()).await;
    assert_eq!(handler.kernel_state(), KernelState::Starting);
    let messages =
        json!([{"id": "the start", "role": "user", "text": "Run the linter before the start."}]);
    let typed = json!({"method": "memory.capture", "session_id": SESSION, "messages": messages});
    assert_eq!(state(typed).await, "accepted");
    drop(held);
    wait(&|| handler.kernel_state() == KernelState::Ready).await;

    let store = handler.memory_store_for_test().unwrap();
    let next =
        json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});
    let waits = |id: &str| (id.to_owned(), None, true);
    let both = ["the archive", "the start"];
    for (days, expected) in [
        (0, both.map(waits)),
        (8, both.map(waits)),
        (22, both.map(expired)),
    ] {
        kernel::test_clock::step(days * DAY_MS);
        for _ in 0..3 {
            kernel::test_clock::step(HOUR_MS);
            assert_eq!(state(next.clone()).await, "disabled");
            pass(&store);
        }
        assert_eq!(rows(&store), expected, "{days} days on");
    }
    handler.shutdown().await.unwrap();
}

/// One call reads the queue and holds its lease. Another session's call is answered `pending` ahead of the queue 23 hours
/// later, so it asks for nothing: 25 hours behind the first call a message of eight days waits on, where the same pass ends
/// one that is past its 30 days.
#[tokio::test]
async fn a_call_that_finds_the_lease_taken_is_no_ask_of_the_queue() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_LEASE_CHILD";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_call_that_finds_the_lease_taken_is_no_ask_of_the_queue),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let store = daemon.memory_store().unwrap();
    let next =
        json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});
    assert_eq!(capture(&daemon, "the 32 days").await, "accepted");
    kernel::test_clock::step(24 * DAY_MS);
    assert_eq!(capture(&daemon, "the 8 days").await, "accepted");
    kernel::test_clock::step(7 * DAY_MS - HOUR_MS);

    assert_eq!(daemon.call(next.clone()).await["state"], "work");
    let second = daemon.bind_another(9, "pi").await;
    kernel::test_clock::step(23 * HOUR_MS);
    assert_eq!(daemon.call_on(second, next).await["state"], "pending");
    for _ in 0..2 {
        kernel::test_clock::step(HOUR_MS);
        pass(&store);
    }
    let waits = ("the 8 days".to_owned(), None, true);
    assert_eq!(rows(&store), [expired("the 32 days"), waits]);
    daemon.shutdown().await;
}

/// A message waits while the machine's clock runs behind. Another one is finished by then, and a third was cleared by an
/// operator's delete of the project's memory as it waited. Then the clock is set right: by
/// 31 days where no harness asks for work, and by eight where one asks each half hour and its model is down. Hours later
/// the message is handed to the model, and the other two are known when they are offered again, so what was deleted does
/// not come back. Rejects a daemon that takes the change of the clock for time in which the message waited: its second
/// pass drops the words, and the 31 days end what it knew of the two.
#[tokio::test]
async fn a_clock_that_is_set_right_drops_no_message_of_a_session() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_SET_RIGHT_CHILD";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_clock_that_is_set_right_drops_no_message_of_a_session),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    let next =
        json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});
    let asked = |work: &serde_json::Value| -> serde_json::Value {
        serde_json::from_str(work["prompt"].as_str().unwrap_or_else(|| panic!("{work}"))).unwrap()
    };
    for (behind_ms, is_model_down) in [(31 * DAY_MS, false), (8 * DAY_MS, true)] {
        let daemon = KernelDaemon::start_with(StartOptions {
            harness: "pi".to_owned(),
            user_tier: true,
            ..StartOptions::default()
        })
        .await;
        let store = daemon.memory_store().unwrap();
        let submit = async |work: &serde_json::Value, mut with: serde_json::Value| {
            with["method"] = json!("memory.capture.submit");
            with["session_id"] = json!(SESSION);
            with["lease"] = work["lease"].clone();
            daemon.call(with).await["state"].clone()
        };
        assert_eq!(capture(&daemon, "the finished").await, "accepted");
        let work = daemon.call(next.clone()).await;
        let output = json!({"version": 1, "decisions": [
            {"message_id": asked(&work)["messages"][0]["id"], "memories": []}]});
        let done = json!({"model": work["model"], "output": output.to_string()});
        assert_eq!(submit(&work, done).await, "processed");
        assert_eq!(capture(&daemon, "the delete").await, "accepted");
        let delete = json!({"op": "erase_project", "operator_id": "operator-1"});
        let deleted = daemon.commit("delete", vec![delete]).await;
        assert_eq!(deleted["state"]["kind"], "available", "{deleted}");
        assert_eq!(capture(&daemon, "the clock").await, "accepted");

        kernel::test_clock::step(behind_ms);
        store.set_boot_for_test(Some(("the boot of a test", behind_ms)));
        for half_hours in 0..=6 {
            if half_hours > 0 {
                kernel::test_clock::step(HOUR_MS / 2);
            }
            if is_model_down {
                let work = daemon.call(next.clone()).await;
                if work["state"] == "work" {
                    let down = json!({"error": "provider_unavailable"});
                    assert_eq!(submit(&work, down).await, "pending");
                }
            }
            pass(&store);
        }
        let finished = ("the finished".to_owned(), None, false);
        let deleted = Some("project_deleted".to_owned());
        let deleted = ("the delete".to_owned(), deleted, false);
        let down = is_model_down.then(|| "provider_unavailable".to_owned());
        let waits = ("the clock".to_owned(), down, true);
        for known in [&finished, &deleted] {
            assert_eq!(capture(&daemon, &known.0).await, "accepted");
        }
        assert_eq!(rows(&store), [finished, deleted, waits], "{behind_ms}");
        kernel::test_clock::step(HOUR_MS);
        let work = daemon.call(next.clone()).await;
        assert_eq!(
            asked(&work)["messages"][0]["text"],
            "Run the linter before the clock."
        );
        daemon.shutdown().await;
        kernel::test_clock::step(-behind_ms - 4 * HOUR_MS);
    }
}

/// The route that a [`KernelDaemon`] binds at its start.
const HOST: RouteHandle = RouteHandle {
    channel: 7,
    epoch: 1,
};

fn clock() -> i64 {
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    i64::try_from(wall.unwrap().as_millis()).unwrap() + kernel::wall_clock_step_ms()
}

/// Hands one part in on `route`, dated `arrived_ms` as the gateway dates it, and answers how many were queued.
async fn hand_in(daemon: &KernelDaemon, route: RouteHandle, id: &str, arrived_ms: i64) -> usize {
    let messages = json!([{"id": id, "role": "user", "created_at_ms": arrived_ms,
        "text": format!("Run the linter before {id}.")}]);
    let request = json!({"method": "memory.capture", "session_id": SESSION, "messages": messages});
    let answer = daemon.call_on(route, request).await;
    assert_eq!(answer["state"], "accepted", "{id}: {answer}");
    answer["jobs"].as_array().unwrap().len()
}

/// For how long by its clock the daemon says on `route` that it passes over what is said, where capture is on.
async fn passed_over_for(daemon: &KernelDaemon, route: RouteHandle) -> Option<i64> {
    let status = json!({"method": "session.status", "session_id": SESSION, "looks": true});
    let status = daemon.call_on(route, status).await;
    assert_eq!(status["capture"], "on", "{status}");
    (status["passed_over_until_ms"].as_i64()).map(|until_ms| until_ms - clock())
}

async fn host_daemon(data: Option<tempfile::TempDir>) -> KernelDaemon {
    KernelDaemon::start_with(StartOptions {
        data,
        harness: daemon::OBSERVATIONAL_HARNESS.to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await
}

/// An operator archives and restores a project while the clock runs ahead, and the clock is set right. What a contract host
/// hands in from then on is queued, also behind a restart. What arrived ahead of the restore is not, by whichever clock
/// its arrival was dated. A message of Pi bears its own time, by which nobody can tell one from the other, and it waits for
/// the clock, as the status says. Rejects a restore that holds a host back by its stamp alone, one whose stamp is lowered to
/// the clock for every harness, and one that holds nothing back once it is ahead of the clock.
#[tokio::test]
async fn a_restore_made_ahead_of_the_clock_holds_back_what_arrived_ahead_of_it_alone() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_RESTORE_CHILD";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_restore_made_ahead_of_the_clock_holds_back_what_arrived_ahead_of_it_alone),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    for days in [1, 8, 31] {
        let ahead_ms = days * DAY_MS;
        let daemon = host_daemon(None).await;
        let pi = daemon.bind_another(9, "pi").await;
        assert_eq!(passed_over_for(&daemon, pi).await, None, "nothing is ahead");
        let before = clock();
        kernel::test_clock::step(ahead_ms);
        let before_by_the_fast_clock = clock();
        // The order of two events is known to the milliseconds of a date.
        tokio::time::sleep(Duration::from_millis(10)).await;
        for (key, archived) in [("archive", true), ("restore", false)] {
            let act =
                json!({"op": "archive_project", "operator_id": "operator-1", "archived": archived});
            daemon.commit(key, vec![act]).await;
        }
        kernel::test_clock::step(-ahead_ms);

        for (id, arrived_ms) in [
            ("the archive", before),
            ("the archive by the fast clock", before_by_the_fast_clock),
        ] {
            let queued = hand_in(&daemon, HOST, id, arrived_ms).await;
            assert_eq!(queued, 0, "{id}, {days} days");
        }
        let queued = hand_in(&daemon, HOST, "the evening", clock()).await;
        assert_eq!(queued, 1, "{days} days");
        assert_eq!(hand_in(&daemon, pi, "Pi's evening", clock()).await, 0);
        let waits_ms = passed_over_for(&daemon, pi).await.unwrap();
        assert!((ahead_ms - HOUR_MS..=ahead_ms).contains(&waits_ms));
        assert_eq!(passed_over_for(&daemon, HOST).await, None);

        let daemon = host_daemon(Some(daemon.shutdown_keeping_data().await)).await;
        let queued = hand_in(&daemon, HOST, "the next day", clock()).await;
        assert_eq!(queued, 1, "{days} days, behind a restart");
        assert_eq!(hand_in(&daemon, HOST, "the restart", before).await, 0);

        // The clock passes the message that Pi dated ahead of the restore, and not the restore.
        kernel::test_clock::step(ahead_ms - HOUR_MS);
        let pi = daemon.bind_another(9, "pi").await;
        let dated_ms = before_by_the_fast_clock - 2 * HOUR_MS;
        assert_eq!(hand_in(&daemon, pi, "Pi's archive", dated_ms).await, 0);
        kernel::test_clock::step(2 * HOUR_MS);
        assert_eq!(hand_in(&daemon, pi, "Pi's next day", clock()).await, 1);
        assert_eq!(passed_over_for(&daemon, pi).await, None);

        // Nor can anybody tell what was typed ahead of a delete from what is typed behind it.
        kernel::test_clock::step(ahead_ms);
        let delete = json!({"method": "session.delete", "session_id": SESSION});
        assert_eq!(daemon.call_on(pi, delete).await["ok"], true);
        kernel::test_clock::step(-ahead_ms);
        assert_eq!(hand_in(&daemon, pi, "Pi's delete", clock()).await, 0);
        let waits_ms = passed_over_for(&daemon, pi).await.unwrap();
        assert!((ahead_ms - HOUR_MS..=ahead_ms).contains(&waits_ms));
        daemon.shutdown().await;
        kernel::test_clock::step(-ahead_ms - HOUR_MS);
    }
}

/// The user turns capture off and on again while the clock runs ahead, and the clock is set right. Each change that the
/// daemon knew of, by a look of an open session or by the bind of a new one, lets through what a host hands in behind it.
/// Where no look of an open session has met a change ahead of the first part, that part can have come ahead of it and is
/// passed over, and the next one is queued. Rejects a change and a settled time that hold a host back by their stamp
/// alone, a bind that takes no look, and a look that counts for what came ahead of it.
#[tokio::test]
async fn a_change_of_the_users_file_ahead_of_the_clock_holds_back_what_arrived_ahead_of_it_alone() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_CHANGE_CHILD";
    const YES: &str = r#"{"history_summarizer": {"model": "test/model"}}"#;
    const NO: &str =
        r#"{"history_summarizer": {"model": "test/model"}, "memory": {"auto_capture": false}}"#;
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(
                a_change_of_the_users_file_ahead_of_the_clock_holds_back_what_arrived_ahead_of_it_alone
            ),
            CHILD,
            YES,
        );
        return;
    }
    let config_home = std::path::PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap());
    let write = async |text| {
        // Each change has a stamp of its own.
        tokio::time::sleep(Duration::from_millis(20)).await;
        std::fs::write(config_home.join("eidnara/eidnara.jsonc"), text).unwrap();
    };
    // The file system stamps by the machine's clock, so here that is the one that ran ahead.
    for ahead_ms in [HOUR_MS, 8 * DAY_MS] {
        let daemon = host_daemon(None).await;
        let pi = daemon.bind_another(9, "pi").await;
        write(NO).await;
        assert_eq!(capture(&daemon, "the no").await, "disabled");
        write(YES).await;
        passed_over_for(&daemon, HOST).await;
        kernel::test_clock::step(-ahead_ms);
        let queued = hand_in(&daemon, HOST, "the yes", clock()).await;
        assert_eq!(queued, 1, "{ahead_ms} ms");
        assert_eq!(hand_in(&daemon, pi, "Pi's yes", clock()).await, 0);
        let waits_ms = passed_over_for(&daemon, pi).await.unwrap();
        assert!((ahead_ms / 2..=ahead_ms + 2_000).contains(&waits_ms));

        write(YES).await;
        for (queued, which) in [(0, "first"), (1, "next")] {
            let handed_in = hand_in(&daemon, HOST, "the change", clock()).await;
            assert_eq!(handed_in, queued, "the {which} one");
        }
        write(YES).await;
        let host = (daemon.bind_another(11, daemon::OBSERVATIONAL_HARNESS)).await;
        // The gateway cuts the time of an arrival to a date that can be a millisecond too early.
        assert_eq!(hand_in(&daemon, host, "the bind", clock() - 1).await, 1);
        daemon.shutdown().await;
        kernel::test_clock::step(ahead_ms);
    }
}

/// A session is deleted while the clock runs 31 days behind, and the clock is set right. The next hours' prunes come from
/// another session of the project. What the agent said in the deleted one is not read, however it comes back, for the 30
/// days that the README promises. Rejects a prune that takes the correction of the clock for the age of the delete's mark.
#[tokio::test]
async fn a_delete_under_a_clock_that_ran_behind_is_known_once_the_clock_is_right() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_DELETE_CHILD";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_delete_under_a_clock_that_ran_behind_is_known_once_the_clock_is_right),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let other = RouteHandle {
        channel: 9,
        epoch: 1,
    };
    let identity = route_identity(daemon.project(), "pi", "another-session");
    let bound = daemon.handler().bind(other, identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    tokio::time::sleep(Duration::from_millis(1_100)).await;

    let said_ms = clock();
    let said = async || {
        let messages = json!([{"id": "answer", "role": "assistant", "created_at_ms": said_ms,
            "text": "The staging service listens on port 4321."}]);
        let request =
            json!({"method": "memory.capture", "session_id": SESSION, "messages": messages});
        let answer = daemon.call(request).await;
        assert_eq!(answer["state"], "accepted", "{answer}");
        answer["jobs"].as_array().unwrap().len()
    };
    assert_eq!(said().await, 1);
    let deleted = daemon
        .call(json!({"method": "session.delete", "session_id": SESSION}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(said().await, 0, "behind the delete");

    let prune = async |id: &str| {
        let messages = json!([{"id": id, "role": "user", "created_at_ms": clock(),
            "text": format!("Run the linter before {id}.")}]);
        let request = json!({"method": "memory.capture", "session_id": "another-session",
            "messages": messages});
        let answer = daemon.call_on(other, request).await;
        assert_eq!(answer["jobs"].as_array().map(Vec::len), Some(1), "{answer}");
    };
    kernel::test_clock::step(31 * DAY_MS);
    let store = daemon.memory_store().unwrap();
    store.set_boot_for_test(Some(("the boot of a test", 31 * DAY_MS)));
    for hours in 1..=3 {
        prune(&format!("hour {hours}")).await;
        kernel::test_clock::step(HOUR_MS + MINUTE_MS);
        assert_eq!(said().await, 0, "{hours} hours behind the correction");
    }
    for days in [26, 3] {
        kernel::test_clock::step(days * DAY_MS - HOUR_MS);
        for hour in ["an", "another"] {
            prune(&format!("{hour} hour behind {days} days")).await;
            kernel::test_clock::step(HOUR_MS + MINUTE_MS);
        }
        assert_eq!(said().await, 0, "{days} days on");
    }
    daemon.shutdown().await;
}
