//! The history summarizer of a daemon whose wall clock is set back while it runs.
//!
//! The daemon is a child process under a preloaded clock (`support::stepped_clock`), so it reads the stepped
//! time through the same `SystemTime::now()` it reads in production, and its monotonic time keeps its pace.
//! One process reads the clock here, the daemon; the test stands in for the harness, which reads none.

#![cfg(target_os = "linux")]

mod support;

use std::time::{Duration, Instant};

use host_runtime::TargetKind;
use serde_json::{Value, json};
use support::direct_host::{BUDGET, Launch, request_json, wait_for_store};
use support::stepped_clock::SteppedClock;

const SESSION: &str = "summarizer-clock";
const HOUR_MS: i64 = 3_600_000;
/// The cooldown behind an abandoned firing is 60 seconds (`HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS`); the test
/// waits this long behind the failure before it asks for a fold again.
const WAITED: Duration = Duration::from_secs(66);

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

fn wait_until(what: &str, mut holds: impl FnMut() -> bool) {
    let deadline = Instant::now() + BUDGET;
    while !holds() {
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Fires the session's summarizer into a provider failure with the daemon's clock `at_failure_ms` from the
/// host's. Then ends the daemon, sets the clock to `afterwards_ms`, starts the daemon again over the same
/// state, waits [`WAITED`] from the failure, and returns what the next full window's pass says of the
/// summarizer.
async fn summarizer_behind_a_failed_firing(at_failure_ms: i64, afterwards_ms: i64) -> Value {
    let root = tempfile::tempdir().expect("fixture state root");
    let config_home = root.path().join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).expect("user tier directory");
    std::fs::write(
        config_home.join("eidnara").join("eidnara.jsonc"),
        r#"{ "history_summarizer": { "model": "test/model" } }"#,
    )
    .expect("user tier");
    let clock = SteppedClock::starting_at(at_failure_ms);
    let start = || {
        let mut launch = Launch::at(root.path().to_path_buf()).config_home(&config_home);
        for (key, value) in clock.env() {
            launch = launch.env(key, &value);
        }
        launch.start()
    };

    let fixture = start();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, SESSION)
        .await;
    wait_for_store(&client, route, SESSION).await;
    assert_eq!(fixture.control(1, "outage-begin")["ok"], true);
    let first = request_json(&client, route, full_window("clock-1")).await;
    assert_eq!(first["history_summarizer"]["fired"], true, "{first}");
    wait_until("the firing's call never failed", || {
        fixture.counters(2)["failed"].as_u64() >= Some(1)
    });
    wait_until("the failed firing never ended", || {
        fixture.control(3, "history-summarizer-live")["result"]["live"] == false
    });
    let failed_at = Instant::now();
    let inside = request_json(&client, route, full_window("clock-2")).await;
    assert_eq!(
        inside["history_summarizer"]["no_fire"], "backoff",
        "a pass inside the cooldown: {inside}"
    );
    client.close().await.expect("the first client closes");
    fixture.shutdown();

    clock.step_to(afterwards_ms);

    let fixture = start();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, SESSION)
        .await;
    wait_for_store(&client, route, SESSION).await;
    tokio::time::sleep(WAITED.saturating_sub(failed_at.elapsed())).await;
    let later = request_json(&client, route, full_window("clock-3")).await;
    client.close().await.expect("the second client closes");
    fixture.shutdown();
    later["history_summarizer"].clone()
}

/// The control: with a clock that does not move, the summarizer fires again once the cooldown has passed.
#[tokio::test]
async fn a_failed_firing_is_followed_by_another_once_its_cooldown_has_passed() {
    let later = summarizer_behind_a_failed_firing(0, 0).await;
    assert_eq!(later["fired"], true, "{later}");
}

/// The daemon's clock reads an hour ahead when the provider fails the session's fold, and is put right
/// inside the cooldown. The failure stored `failure_backoff_at_ms` as that reading and a minute, in the
/// session's durable state, and each later pass compares it with the clock: the session is not folded until
/// the clock has passed the stamp again, an hour and a minute later. The daemon is started again behind the
/// step, and the stamp is still there.
#[tokio::test]
async fn a_failed_firing_is_followed_by_another_once_its_cooldown_has_passed_where_the_clock_was_set_back_an_hour()
 {
    let later = summarizer_behind_a_failed_firing(HOUR_MS, 0).await;
    assert_eq!(
        later["fired"], true,
        "what the pass 66 seconds behind the failure says of the summarizer: {later}"
    );
}
