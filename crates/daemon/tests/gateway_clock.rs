//! The portable gateway and its daemon under wall clocks that step and that disagree.
//!
//! The daemon and each `eidnara-host gateway` process are children under preloaded clocks of their own
//! (`support::stepped_clock`), so one of the two can step while the other keeps the host's time and while both
//! keep their monotonic pace. A session binds, finds and reads; one clock steps; the same session and a second
//! one ask again. The answers behind the step are compared with those ahead of it. The seeded memories carry
//! no expiry, so the contract's one rule that reads the system clock has nothing to leave out.

#![cfg(target_os = "linux")]

mod support;

use std::process::Stdio;
use std::time::Duration;

use host_runtime::TargetKind;
use serde_json::{Value, json};
use support::direct_host::{Launch, wait_for_store};
use support::gateway_process::{GatewayProcess, bind, find, gateway_command, handle_of, put, read};
use support::stepped_clock::SteppedClock;

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;
const WORKSPACE: &str = "ws-quiet-harbor";
const QUERY: &str = "lantern stair";
/// The daemon's cleanup pass runs every 30 seconds; a wait this long holds one pass behind the step.
const ONE_CLEANUP_PASS: Duration = Duration::from_secs(40);

#[derive(Clone, Copy, Debug)]
enum Stepped {
    Daemon,
    Gateway,
    /// Neither steps: both clocks stand still at the reading they have.
    Both,
}

/// What a Find and a Read of one session answer, without their request ids.
fn answers(process: &mut GatewayProcess, handle: &str, key: &str, round: &str) -> Value {
    let mut found = process.exchange(&find(&format!("f-{round}"), handle, QUERY));
    let mut content = process.exchange(&read(&format!("r-{round}"), handle, key, 1));
    for (answer, id) in [
        (&mut found, format!("f-{round}")),
        (&mut content, format!("r-{round}")),
    ] {
        assert_eq!(answer["request_id"], id.as_str(), "{answer}");
        answer.as_object_mut().unwrap().remove("request_id");
    }
    json!({"find": found, "read": content})
}

/// Runs the session described in the module's head with `who`'s clock stepped by `step_ms`, and returns each
/// difference between an answer behind the step and the answer ahead of it. With `wait`, the test waits that
/// long behind the step before it asks again.
async fn differences(who: Stepped, step_ms: i64, wait: Option<Duration>) -> Vec<String> {
    let state = tempfile::tempdir().expect("state root");
    let config_home = state.path().join("config-home");
    std::fs::create_dir(&config_home).expect("user tier");
    let daemon_clock = SteppedClock::starting_at(0);
    let gateway_clock = SteppedClock::starting_at(0);
    let mut launch = Launch::at(state.path().to_path_buf()).config_home(&config_home);
    for (key, value) in daemon_clock.env() {
        launch = launch.env(key, &value);
    }
    let fixture = launch.start();
    {
        let client = fixture.client().await;
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
            .await;
        wait_for_store(&client, route, "readiness").await;
        client.close().await.expect("the readiness client closes");
    }
    std::fs::write(
        fixture
            .root()
            .join("eidnara")
            .join("portable-seeding.marker"),
        b"",
    )
    .expect("the seeding marker");
    let seed = |name: &str, summary: &str| {
        let output = gateway_command(fixture.root(), &["--seed", &put(WORKSPACE, name, summary)])
            .stdin(Stdio::null())
            .output()
            .expect("the seeding run");
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let written: Value = serde_json::from_slice(&output.stdout).expect("the written memory");
        written["object_id"]
            .as_str()
            .expect("an object id")
            .to_owned()
    };
    let key = seed("lantern", "the lantern rests under the third stair");
    seed("hook", "a lantern hangs by the stair");
    let gateway = || {
        let mut command = gateway_command(fixture.root(), &[]);
        command.envs(gateway_clock.env());
        GatewayProcess::spawn(command)
    };

    let mut first = gateway();
    let handle = handle_of(&first.exchange(&bind("b-1", WORKSPACE)), "b-1");
    let ahead = answers(&mut first, &handle, &key, "1");
    assert_eq!(ahead["read"]["outcome"], "content", "{ahead}");
    assert_eq!(
        ahead["find"]["results"].as_array().map(Vec::len),
        Some(2),
        "{ahead}"
    );

    match who {
        Stepped::Daemon => daemon_clock.step_to(step_ms),
        Stepped::Gateway => gateway_clock.step_to(step_ms),
        Stepped::Both => {
            daemon_clock.stand_still_at(step_ms);
            gateway_clock.stand_still_at(step_ms);
        }
    }
    if let Some(wait) = wait {
        tokio::time::sleep(wait).await;
    }

    let mut differences = Vec::new();
    let behind = answers(&mut first, &handle, &key, "2");
    if behind != ahead {
        differences.push(format!(
            "the bound session: {behind} where it answered {ahead}"
        ));
    }
    let mut second = gateway();
    let bound = second.exchange(&bind("b-2", WORKSPACE));
    match bound["handle"].as_str() {
        Some(handle) if bound.get("refusal").is_none() => {
            let fresh = answers(&mut second, handle, &key, "3");
            if fresh != ahead {
                differences.push(format!(
                    "a session bound behind the step: {fresh} where the first answered {ahead}"
                ));
            }
        }
        _ => differences.push(format!("a Bind behind the step: {bound}")),
    }
    for (name, process) in [("first", first), ("second", second)] {
        let (status, left, stderr) = process.finish();
        if status != 0 || !left.is_empty() {
            differences.push(format!(
                "the {name} gateway ended with {status}, {left:?}: {stderr}"
            ));
        }
    }
    fixture.shutdown();
    differences
}

#[tokio::test]
async fn a_daemon_whose_clock_is_set_back_an_hour_serves_its_gateways_as_before() {
    assert_eq!(
        differences(Stepped::Daemon, -HOUR_MS, None).await,
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn a_daemon_whose_clock_steps_a_day_ahead_serves_its_gateways_as_before() {
    assert_eq!(
        differences(Stepped::Daemon, DAY_MS, None).await,
        Vec::<String>::new()
    );
}

/// The daemon's cleanup runs one pass on a clock 31 days ahead, past every retention window of the stores.
#[tokio::test]
async fn a_daemon_that_cleans_up_once_on_a_clock_31_days_ahead_serves_its_gateways_as_before() {
    assert_eq!(
        differences(Stepped::Daemon, 31 * DAY_MS, Some(ONE_CLEANUP_PASS)).await,
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn a_gateway_whose_clock_is_set_back_an_hour_answers_as_before() {
    assert_eq!(
        differences(Stepped::Gateway, -HOUR_MS, None).await,
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn a_gateway_whose_clock_steps_a_day_ahead_answers_as_before() {
    assert_eq!(
        differences(Stepped::Gateway, DAY_MS, None).await,
        Vec::<String>::new()
    );
}

/// Both wall clocks stand still from the middle of the session on, while monotonic time runs.
#[tokio::test]
async fn a_gateway_and_a_daemon_whose_clocks_stand_still_answer_as_before() {
    assert_eq!(
        differences(Stepped::Both, 0, None).await,
        Vec::<String>::new()
    );
}
