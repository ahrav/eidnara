//! The capture queue of a daemon whose wall clock is set back while it runs.
//!
//! The daemon is a child process under a preloaded clock (`support::stepped_clock`), so it reads the stepped
//! time through the same `SystemTime::now()` it reads in production, and its monotonic time keeps its pace.
//! One process reads the clock here, the daemon; the test stands in for the harness, which reads none.

#![cfg(target_os = "linux")]

mod support;

use std::time::{Duration, Instant};

use host_runtime::TargetKind;
use serde_json::{Value, json};
use support::direct_host::{Launch, request_json, wait_for_store};
use support::stepped_clock::SteppedClock;

const SESSION: &str = "capture-clock";
const HOUR_MS: i64 = 3_600_000;
/// How long the test asks for the turn again after its failed dispatch. A first failed dispatch waits one
/// second (`capture_retry_delay_ms`), and the longest wait any dispatch asks for is 128 seconds.
const ASKED_FOR: Duration = Duration::from_secs(8);

/// What the test does to the daemon's clock behind the failed dispatch.
enum Afterwards {
    /// Sets it to the host's clock and this many milliseconds.
    SetTo(i64),
    /// Holds it at the reading it has.
    StandsStill,
}

/// Queues one turn, issues its extraction, and answers that the provider could not be reached, with the
/// daemon's clock `at_failure_ms` from the host's. Then does `afterwards` to the clock and asks for the
/// queue's next work until it is the turn again or [`ASKED_FOR`] has passed. Returns each distinct answer's
/// state in the order met.
async fn states_behind_a_failed_dispatch(
    at_failure_ms: i64,
    afterwards: Afterwards,
) -> Vec<String> {
    let root = tempfile::tempdir().expect("fixture state root");
    let config_home = root.path().join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).expect("user tier directory");
    std::fs::write(
        config_home.join("eidnara").join("eidnara.jsonc"),
        r#"{ "history_summarizer": { "model": "test/model" } }"#,
    )
    .expect("user tier");
    let clock = SteppedClock::starting_at(at_failure_ms);
    let mut launch = Launch::at(root.path().to_path_buf()).config_home(&config_home);
    for (key, value) in clock.env() {
        launch = launch.env(key, &value);
    }
    let fixture = launch.start();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, SESSION)
        .await;
    wait_for_store(&client, route, SESSION).await;
    let ask = |body: Value| request_json(&client, route, body);

    let queued = ask(
        json!({"method": "memory.capture", "session_id": SESSION, "messages": [
            {"id": "typed-rule", "role": "user", "text": "Always run the linter before a commit."},
        ]}),
    )
    .await;
    assert_eq!(queued["jobs"].as_array().map(Vec::len), Some(1), "{queued}");
    let next =
        json!({"method": "memory.capture.next", "session_id": SESSION, "model": "fixture/model"});
    let work = ask(next.clone()).await;
    assert_eq!(work["state"], "work", "{work}");
    let failed = ask(json!({
        "method": "memory.capture.submit",
        "session_id": SESSION,
        "lease": work["lease"],
        "error": "provider_unavailable",
    }))
    .await;
    assert_eq!(failed["state"], "pending", "{failed}");

    match afterwards {
        Afterwards::SetTo(step_ms) => clock.step_to(step_ms),
        Afterwards::StandsStill => clock.stand_still_at(at_failure_ms),
    }

    let mut states: Vec<String> = Vec::new();
    let until = Instant::now() + ASKED_FOR;
    while Instant::now() < until {
        let answer = ask(next.clone()).await;
        let state = answer["state"].as_str().unwrap_or("no state").to_owned();
        if states.last() != Some(&state) {
            states.push(state.clone());
        }
        if state == "work" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let status = ask(json!({"method": "memory.capture.status", "session_id": SESSION})).await;
    assert_eq!(status["pending"], 1, "the turn is still queued: {status}");
    drop(client);
    fixture.shutdown();
    states
}

/// The control: with a clock that does not move, the turn is offered again inside the eight seconds.
#[tokio::test]
async fn a_failed_dispatch_is_offered_again_after_its_backoff() {
    let states = states_behind_a_failed_dispatch(0, Afterwards::SetTo(0)).await;
    assert_eq!(
        states.last().map(String::as_str),
        Some("work"),
        "{states:?}"
    );
}

/// The daemon's clock reads an hour ahead when the provider fails the turn's extraction, and is put right
/// before the retry: a time service's correction of a clock that started wrong. The failure stored
/// `retry_at_ms` as that reading and one second, and the queue offers the turn once the clock has passed it
/// again, an hour later.
#[tokio::test]
async fn a_failed_dispatch_is_offered_again_after_its_backoff_where_the_clock_was_set_back_an_hour()
{
    let states = states_behind_a_failed_dispatch(HOUR_MS, Afterwards::SetTo(0)).await;
    assert_eq!(
        states.last().map(String::as_str),
        Some("work"),
        "the states of `memory.capture.next` over eight seconds behind the failure: {states:?}"
    );
}

/// The daemon's wall clock stands still from the failure on, while its monotonic time runs. The failure
/// stored `retry_at_ms` as the standing reading and one second, which the clock never reaches: the turn
/// waits for as long as the clock stands.
#[tokio::test]
async fn a_failed_dispatch_is_offered_again_after_its_backoff_where_the_clock_stands_still() {
    let states = states_behind_a_failed_dispatch(0, Afterwards::StandsStill).await;
    assert_eq!(
        states.last().map(String::as_str),
        Some("work"),
        "the states of `memory.capture.next` over eight seconds behind the failure: {states:?}"
    );
}
