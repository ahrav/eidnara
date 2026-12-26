//! The capture queue of a daemon whose wall clock is set back while it runs.
//!
//! The clock steps through `kernel::test_clock`, which every clock reading of the capture queue adds, while
//! monotonic time keeps its pace. The step is process-wide, and the summarizer's model is a setting of the user
//! tier alone, so the daemon runs in a child of this test binary with a configuration home of its own.

#![cfg(unix)]

mod support;

use std::time::Duration;

use serde_json::json;
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};
use tokio::time::Instant;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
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
