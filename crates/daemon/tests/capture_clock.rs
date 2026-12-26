//! The capture queue of a daemon whose wall clock is set back while it runs.
//!
//! The clock steps through `kernel::test_clock`, which every clock reading of the capture queue adds, while
//! monotonic time keeps its pace. The step is process-wide, and the summarizer's model is a setting of the user
//! tier alone, so the daemon runs in a child of this test binary with a configuration home of its own.

#![cfg(unix)]

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};
use tokio::time::Instant;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
/// How long the test asks for the turn again behind its failed dispatch. The queue holds a turn for one second
/// behind its first failed dispatch.
const ASKED_FOR: Duration = Duration::from_secs(8);

/// Queues one turn, issues its extraction and answers that the provider could not be reached, the answer with the
/// clock `ahead_ms` ahead of the host's. Then puts the clock right and asks for the queue's next work, which is the
/// turn again before [`ASKED_FOR`] has passed and `pending` until then.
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
    // The stored deadline stands a second ahead of the clock at the failure, so a minute behind that clock it is
    // near enough to hold the turn. With no deadline stored, or one by another clock, the turn is offered here.
    kernel::test_clock::step(-MINUTE_MS);
    let held = daemon.call(next.clone()).await;
    assert_eq!(held["state"], "pending", "{held}");
    kernel::test_clock::step(MINUTE_MS - ahead_ms);

    let until = Instant::now() + ASKED_FOR;
    let mut last = Value::Null;
    loop {
        let answer = tokio::time::timeout_at(until, daemon.call(next.clone())).await;
        // An answer that is ready past the deadline still ends the call, so the clock is read behind it.
        let (Ok(answer), true) = (answer, Instant::now() <= until) else {
            panic!(
                "no work within {ASKED_FOR:?} of a failure {ahead_ms} ms ahead; the last answer: {last}"
            );
        };
        if answer["state"] == "work" {
            break;
        }
        assert_eq!(answer["state"], "pending", "{answer}");
        last = answer;
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    daemon.shutdown().await;
}

/// The clock reads an hour ahead when the provider fails a turn's extraction, and is put right before the retry:
/// a time service's correction of a clock that started wrong. The control is the same failure under a clock that
/// does not move.
#[tokio::test]
async fn a_failed_dispatch_is_offered_again_within_seconds_where_the_clock_was_set_back_an_hour() {
    const CHILD: &str = "EIDNARA_TEST_CAPTURE_CLOCK_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let config_home = tempfile::tempdir().unwrap();
        let tier = config_home.path().join("eidnara");
        std::fs::create_dir(&tier).unwrap();
        std::fs::write(
            tier.join("eidnara.jsonc"),
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        )
        .unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg(stringify!(
                a_failed_dispatch_is_offered_again_within_seconds_where_the_clock_was_set_back_an_hour
            ))
            .arg("--nocapture")
            .env("XDG_CONFIG_HOME", config_home.path())
            .env(CHILD, "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "the daemon's child failed:\n{stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    a_failed_dispatch_is_offered_again(0).await;
    a_failed_dispatch_is_offered_again(HOUR_MS).await;
}
