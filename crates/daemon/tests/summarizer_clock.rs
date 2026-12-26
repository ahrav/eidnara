//! The history summarizer of a daemon whose wall clock is put right behind a failed fold.
//!
//! The daemon runs in process with no host connection, so every fold fails as it connects, and stores the end of its cooldown. The wall clock steps through `kernel::test_clock`.

#![cfg(unix)]

mod support;

use std::time::{Duration, Instant};

use support::direct_host::write_summarizer_user_tier;
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, foldable_transform};
use support::stepped_clock::{CLOCK, ClockSteps};

const HOUR_MS: i64 = 3_600_000;
/// Behind the failure, and past the 60 seconds of the cooldown it stores.
const PAST_COOLDOWN_MS: i64 = 66_000;

/// Waits for the fold at work to end, and returns how many folds of the session have failed as they connected.
async fn connect_failures(daemon: &KernelDaemon) -> u64 {
    let deadline = Instant::now() + Duration::from_secs(20);
    while daemon.handler().history_summarizer_live_for_test() {
        assert!(Instant::now() < deadline, "the failed fold never ended");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let store = daemon.memory_store().unwrap();
    let summarizer = store.load(SESSION).unwrap().meta.history_summarizer;
    summarizer.counters.connect_failed
}

/// Fails a fold while the clock reads `ahead_ms` ahead, puts the clock right, and sends a full window [`PAST_COOLDOWN_MS`] behind the failure: that pass fires, and its fold gets as far as the first one did.
async fn a_failed_fold_is_followed_by_another_attempt(ahead_ms: i64) {
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let data = tempfile::tempdir().unwrap();
    let config_home = write_summarizer_user_tier(data.path());

    clock.step(ahead_ms);
    let daemon = KernelDaemon::start_with(StartOptions {
        data: Some(data),
        config_home: Some(config_home),
        ..StartOptions::default()
    })
    .await;
    let first = daemon.call(foldable_transform("clock-1")).await;
    assert_eq!(first["history_summarizer"]["fired"], true, "{first}");
    assert_eq!(connect_failures(&daemon).await, 1);
    let inside = daemon.call(foldable_transform("clock-2")).await;
    assert_eq!(
        inside["history_summarizer"]["no_fire"], "backoff",
        "a pass inside the cooldown: {inside}"
    );

    clock.step(PAST_COOLDOWN_MS - ahead_ms);
    let later = daemon.call(foldable_transform("clock-3")).await;
    let later = &later["history_summarizer"];
    assert_eq!(later["fired"], true, "{later}");
    assert_eq!(connect_failures(&daemon).await, 2, "{later}");
    daemon.shutdown().await;
}

/// The control: with a clock that reads true, another fold is attempted once the cooldown has passed.
#[tokio::test]
async fn a_failed_fold_is_followed_by_another_once_its_cooldown_has_passed() {
    a_failed_fold_is_followed_by_another_attempt(0).await;
}

/// The end the failure stored stands two hours ahead of the clock that was put right, longer than any cooldown.
#[tokio::test]
async fn a_fold_that_failed_two_hours_ahead_is_followed_by_another_once_the_clock_is_put_right() {
    a_failed_fold_is_followed_by_another_attempt(2 * HOUR_MS).await;
}
