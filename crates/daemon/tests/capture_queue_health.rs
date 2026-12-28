//! The capture queue as the daemon's health report counts it, which `host.status` serves as `metrics.memory_capture`.
//!
//! One statement the user typed is taken through the states it can hold: waiting for its first reading, leased to
//! a run, given back, resting behind a provider that gave no answer with the pause's end ahead of the clock and
//! behind it, and stored. A second one is deleted with its session while it waits. Each step takes a sample, reads the
//! health report and holds its counts to what the step made. The test stands in the harness's place, as the tests of
//! `capture_clock.rs` do, and steps the wall clock through `kernel::test_clock`, which leaves the host's clock as it
//! is; the summarizer chain is a setting of the user's tier, so the daemon runs in a child of this test binary.
//!
//! The daemon of these tests runs no sampler of its own, so a report changes behind a sample of the test alone.

#![cfg(unix)]

mod support;

use host_runtime::CompositeComponent as _;
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, whole_answer};

const CHILD: &str = "EIDNARA_TEST_CAPTURE_QUEUE_HEALTH_CHILD";
const MODEL: &str = "test/model";
/// Longer than the longest wait behind a dispatch, 128 s.
const PAST_THE_RETRY_MS: i64 = 129_000;
const MINUTE_MS: u64 = 60_000;

/// The `memory_capture` block of the health report behind a new sample, without the reading of the clock.
async fn queue(daemon: &KernelDaemon) -> Value {
    daemon.handler().sample_capture_queue_for_test().await;
    let metrics = daemon.handler().health().await.metrics.expect("metrics");
    let mut block = metrics["memory_capture"].clone();
    let sampled = block
        .as_object_mut()
        .expect("the block")
        .remove("sampled_at_ms");
    assert!(sampled.is_some_and(|at| at.is_u64()), "{metrics}");
    block
}

/// The block's counts in the order waiting, leased, retrying, paused, prepared; stored, given up, ended, refused.
fn counts(block: &Value) -> [u64; 9] {
    [
        "waiting", "leased", "retrying", "paused", "prepared", "stored", "given_up", "ended",
        "refused",
    ]
    .map(|name| {
        block[name]
            .as_u64()
            .unwrap_or_else(|| panic!("{name} in {block}"))
    })
}

async fn offer(daemon: &KernelDaemon, session: &str, id: &str, text: &str) {
    let offered = daemon
        .call(
            json!({"method": "memory.capture", "session_id": session, "messages": [
                {"id": id, "role": "user", "text": text},
            ]}),
        )
        .await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
}

/// The next work. A claim that a loaded host held for over a second is answered `pending` and leaves its source as it was,
/// so it is asked again.
async fn next(daemon: &KernelDaemon) -> Value {
    for _ in 0..30 {
        let work = daemon
            .call(json!({"method": "memory.capture.next", "session_id": SESSION, "model": MODEL}))
            .await;
        if work["state"] != "pending" {
            assert_eq!(work["state"], "work", "{work}");
            return work;
        }
    }
    panic!("no claim got work");
}

/// Ends `work` as a plugin does where the provider gave no answer.
async fn unanswered(daemon: &KernelDaemon, work: &Value) {
    let ended = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "error": "provider_unavailable"}),
        )
        .await;
    assert_eq!(ended["state"], "pending", "{ended}");
}

/// A report that read the store itself would hold the block ahead of the first sample and count the second statement
/// ahead of the second one.
#[tokio::test]
async fn the_report_changes_only_behind_a_sample() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let waiting = async || {
        let metrics = daemon.handler().health().await.metrics.expect("metrics");
        metrics
            .get("memory_capture")
            .map(|queue| queue["waiting"].clone())
    };
    offer(&daemon, SESSION, "first", "Tabs are four spaces wide.").await;
    assert_eq!(waiting().await, None);
    daemon.handler().sample_capture_queue_for_test().await;
    assert_eq!(waiting().await, Some(json!(1)));
    offer(&daemon, SESSION, "second", "Use British spelling.").await;
    assert_eq!(waiting().await, Some(json!(1)));
    daemon.handler().sample_capture_queue_for_test().await;
    assert_eq!(waiting().await, Some(json!(2)));
    daemon.shutdown().await;
}

/// A report that left the lease out would count the dispatched statement as given back; one that read the pause
/// without the clock would keep it paused behind the pause's end; one that counted every row of a deleted session
/// would count the stored statement as ended.
#[tokio::test]
async fn the_health_report_counts_a_typed_statement_in_each_state_it_holds() {
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(the_health_report_counts_a_typed_statement_in_each_state_it_holds),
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
    assert_eq!(counts(&queue(&daemon).await), [0; 9]);

    offer(
        &daemon,
        SESSION,
        "typed-rule",
        "Always run the linter before a commit.",
    )
    .await;
    let waiting = queue(&daemon).await;
    assert_eq!(counts(&waiting), [1, 0, 0, 0, 0, 0, 0, 0, 0], "{waiting}");

    let work = next(&daemon).await;
    let leased = queue(&daemon).await;
    assert_eq!(counts(&leased), [0, 1, 0, 0, 0, 0, 0, 0, 0], "{leased}");

    // The first extraction without an answer gives the statement back.
    unanswered(&daemon, &work).await;
    let given_back = queue(&daemon).await;
    assert_eq!(
        counts(&given_back),
        [0, 0, 1, 0, 0, 0, 0, 0, 0],
        "{given_back}"
    );

    // The third one lets it rest: half an hour where no other statement was answered meanwhile.
    for _ in 0..2 {
        kernel::test_clock::step(PAST_THE_RETRY_MS);
        let work = next(&daemon).await;
        unanswered(&daemon, &work).await;
    }
    let paused = queue(&daemon).await;
    assert_eq!(counts(&paused), [0, 0, 0, 1, 0, 0, 0, 0, 0], "{paused}");
    let ends_in = paused["next_pause_end_in_ms"].as_u64().unwrap();
    assert!(
        (29 * MINUTE_MS..=30 * MINUTE_MS).contains(&ends_in),
        "{paused}"
    );
    // Two retries of 129 s each have passed since the statement was typed.
    let age = paused["oldest_pending_age_ms"].as_u64().unwrap();
    assert!((4 * MINUTE_MS..5 * MINUTE_MS).contains(&age), "{paused}");

    // A minute past the pause's end the statement is one that was given back, and no pause is ahead.
    kernel::test_clock::step(31 * 60_000);
    let resumed = queue(&daemon).await;
    assert_eq!(counts(&resumed), [0, 0, 1, 0, 0, 0, 0, 0, 0], "{resumed}");
    assert_eq!(resumed["next_pause_end_in_ms"], 0, "{resumed}");

    let work = next(&daemon).await;
    let answered = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": whole_answer(&work)}),
        )
        .await;
    assert_eq!(answered["state"], "processed", "{answered}");
    let stored = queue(&daemon).await;
    assert_eq!(counts(&stored), [0, 0, 0, 0, 0, 1, 0, 0, 0], "{stored}");
    assert_eq!(stored["oldest_pending_age_ms"], 0, "{stored}");

    // A statement that waits when its session is deleted is counted as ended, and the stored one of that
    // session is not.
    offer(
        &daemon,
        SESSION,
        "second-rule",
        "Tabs are four spaces wide.",
    )
    .await;
    let deleted = daemon
        .call(json!({"method": "session.delete", "session_id": SESSION}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    let ended = queue(&daemon).await;
    assert_eq!(counts(&ended), [0, 0, 0, 0, 0, 1, 0, 1, 0], "{ended}");
    daemon.shutdown().await;
}

/// A project is filled to one below its bound of 1,024, and one request then brings three more. It stops at the first
/// that the full queue refuses, so it counts once. A claim then leases a batch of more than one source. A report that
/// counted each message of the request, or one source a lease, fails here.
#[tokio::test]
async fn a_refused_request_counts_once_and_a_lease_counts_each_source_of_its_batch() {
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_refused_request_counts_once_and_a_lease_counts_each_source_of_its_batch),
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
    let request = async |ids: std::ops::Range<usize>| {
        let messages: Vec<Value> = ids
            .map(|id| json!({"id": format!("m-{id}"), "role": "user", "text": format!("Rule {id} holds.")}))
            .collect();
        daemon
            .call(json!({"method": "memory.capture", "session_id": SESSION, "messages": messages}))
            .await
    };
    for from in (0..1_023).step_by(16) {
        let offered = request(from..(from + 16).min(1_023)).await;
        assert_eq!(offered["state"], "accepted", "{offered}");
    }
    let refused = request(1_023..1_026).await;
    assert_eq!(refused["state"], "queue_full", "{refused}");
    assert_eq!(refused["accepted"].as_array().map(Vec::len), Some(1));
    let full = queue(&daemon).await;
    assert_eq!(counts(&full), [1_024, 0, 0, 0, 0, 0, 0, 0, 1], "{full}");

    let work = next(&daemon).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let batch = prompt["messages"].as_array().unwrap().len() as u64;
    assert!(batch > 1, "{prompt}");
    let leased = queue(&daemon).await;
    assert_eq!(
        counts(&leased),
        [1_024 - batch, batch, 0, 0, 0, 0, 0, 0, 1],
        "{leased}"
    );
    daemon.shutdown().await;
}
