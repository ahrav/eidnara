//! The history summarizer of a daemon whose wall clock is put right behind a failed fold.
//!
//! The daemon runs in process with no host connection, so every fold fails as it connects, and stores the end of its cooldown. The wall clock steps through `kernel::test_clock`.

mod support;

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};
use support::stepped_clock::{CLOCK, ClockSteps};

const HOUR_MS: i64 = 3_600_000;
/// Behind the failure, and past the 60 seconds of the cooldown it stores.
const PAST_COOLDOWN_MS: i64 = 66_000;

/// A window at 90% of its context limit: eighty user messages of 800 words each.
fn full_window(revision: &str) -> Value {
    let messages: Vec<Value> = (1..=80)
        .map(|ordinal| {
            json!({
                "mid": format!("m{ordinal}"),
                "ordinal": ordinal,
                "ck": {
                    "role": "user",
                    "content": [{"kind": {"type": "text", "text": format!("message {ordinal} {}", "word ".repeat(800))}}],
                    "meta": {"harness_id": format!("m{ordinal}")}
                }
            })
        })
        .collect();
    json!({
        "kind": "transform",
        "boundary": null,
        "base_revision": revision,
        "session_id": SESSION,
        "serializer_profile": "owned-llmrunner",
        "render_config": "clock-config",
        "usage": {"current_total_input_tokens": 45_000, "context_limit_tokens": 50_000},
        "messages": messages,
    })
}

/// Fails a fold while the clock reads `ahead_ms` ahead, puts the clock right, and returns what a full window's pass says of the summarizer [`PAST_COOLDOWN_MS`] behind the failure.
async fn summarizer_behind_a_failed_fold(ahead_ms: i64) -> Value {
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let data = tempfile::tempdir().unwrap();
    let config_home = data.path().join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).unwrap();
    std::fs::write(
        config_home.join("eidnara/eidnara.jsonc"),
        r#"{ "history_summarizer": { "model": "test/model" } }"#,
    )
    .unwrap();
    // SAFETY: `CLOCK` holds every other test of this binary, and this test's daemon has yet to start, so no thread
    // reads the environment outside the standard library's own lock.
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &config_home) };

    clock.step(ahead_ms);
    let daemon = KernelDaemon::start_with(StartOptions {
        data: Some(data),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let first = daemon.call(full_window("clock-1")).await;
    assert_eq!(first["history_summarizer"]["fired"], true, "{first}");
    let deadline = Instant::now() + Duration::from_secs(20);
    while daemon.handler().history_summarizer_live_for_test() {
        assert!(Instant::now() < deadline, "the failed fold never ended");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let inside = daemon.call(full_window("clock-2")).await;
    assert_eq!(
        inside["history_summarizer"]["no_fire"], "backoff",
        "a pass inside the cooldown: {inside}"
    );

    clock.step(PAST_COOLDOWN_MS - ahead_ms);
    let later = daemon.call(full_window("clock-3")).await;
    daemon.shutdown().await;
    later["history_summarizer"].clone()
}

/// The control: with a clock that reads true, the session is folded again once the cooldown has passed.
#[tokio::test]
async fn a_failed_fold_is_followed_by_another_once_its_cooldown_has_passed() {
    let later = summarizer_behind_a_failed_fold(0).await;
    assert_eq!(later["fired"], true, "{later}");
}

/// The end the failure stored stands two hours ahead of the clock that was put right, longer than any cooldown.
#[tokio::test]
async fn a_fold_that_failed_two_hours_ahead_is_followed_by_another_once_the_clock_is_put_right() {
    let later = summarizer_behind_a_failed_fold(2 * HOUR_MS).await;
    assert_eq!(later["fired"], true, "{later}");
}
