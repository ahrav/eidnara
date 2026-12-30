//! A `memory.capture` request that the host has admitted before its session's deletion, and that the daemon reads
//! only after it, stores nothing of the deleted session. A session that comes back is captured by the times of its
//! messages, also behind a restart.

#![cfg(unix)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use host_runtime::inbound_copy_gate::{INLINE_COPY_MAX_BYTES, hold_inbound_copies_of_len};
use serde_json::{Value, json};
use support::direct_host::request_json;
use support::in_process_host::{Host, watchdog};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, whole_answer};

fn capture(id: &str, text: &str) -> Value {
    json!({"method": "memory.capture", "session_id": SESSION, "messages": [
        {"id": id, "role": "user", "text": text},
    ]})
}

/// The host copies a body over [`INLINE_COPY_MAX_BYTES`] on a blocking thread before the daemon sees it. The copy is
/// held there until the deletion has answered.
#[tokio::test]
async fn a_request_that_is_still_being_read_when_its_session_is_deleted_stores_nothing() {
    // The queue takes the text of the harnesses that Eidnara supports alone.
    let host = Host::start_as(Arc::new(KernelDaemon::start().await), None, "pi").await;
    let ask = |body: Value| watchdog(request_json(&host.client, host.route, body));
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});

    let stored = ask(capture("before", "Use port 4321 for staging.")).await;
    assert_eq!(stored["jobs"].as_array().map(Vec::len), Some(1), "{stored}");
    assert_eq!(ask(status.clone()).await["pending"], 1);

    let long = capture("overtaken", &"note ".repeat(INLINE_COPY_MAX_BYTES / 5));
    let len = serde_json::to_vec(&long).unwrap().len();
    assert!(len > INLINE_COPY_MAX_BYTES, "{len}");
    let hold = hold_inbound_copies_of_len(u32::try_from(len).unwrap());
    let (overtaken, ()) = tokio::join!(ask(long), async {
        watchdog(async {
            while hold.started() == 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await;
        let deleted = ask(json!({"method": "session.delete", "session_id": SESSION})).await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        hold.release();
    });
    assert_eq!(overtaken, json!({"state": "accepted", "jobs": []}));
    assert_eq!(ask(status).await["pending"], 0);
    host.stop().await;
}

/// A message with no time is kept out by the deleted ids, which the daemon holds in memory alone, so it is captured once
/// its session comes back under the old id behind a restart over the same store.
#[tokio::test]
async fn a_session_that_comes_back_after_a_restart_is_captured_again() {
    let start = |data| {
        KernelDaemon::start_with(StartOptions {
            data,
            harness: "pi".to_owned(),
            ..StartOptions::default()
        })
    };
    let offer = capture("again", "Use port 4321 for staging.");
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    let delete = json!({"method": "session.delete", "session_id": SESSION});

    let first = start(None).await;
    let stored = first.call(offer.clone()).await;
    assert_eq!(stored["jobs"].as_array().map(Vec::len), Some(1), "{stored}");
    assert_eq!(first.call(delete).await["ok"], true);
    assert_eq!(
        first.call(offer.clone()).await,
        json!({"state": "accepted", "jobs": []})
    );
    assert_eq!(first.call(status.clone()).await["pending"], 0);

    let second = start(Some(first.shutdown_keeping_data().await)).await;
    let stored = second.call(offer).await;
    assert_eq!(stored["jobs"].as_array().map(Vec::len), Some(1), "{stored}");
    assert_eq!(second.call(status).await["pending"], 1);
    second.shutdown().await;
}

/// A session has a message that was read and one that waits, and is deleted. Neither is taken again, in the same life of
/// the daemon or behind a restart, and neither is one said at the very millisecond of the delete. What is said behind the
/// delete is taken at once, also out of one request with a message of each kind. Fails where the daemon judges by the id,
/// where it keeps the times in memory alone, and where it passes over a whole request.
#[tokio::test]
async fn a_session_that_comes_back_is_captured_by_the_times_of_its_messages() {
    const CHILD: &str = "EIDNARA_TEST_DELETED_SESSION_CAPTURE_CHILD";
    const MODEL: &str = "test/model";
    const MINUTE_MS: i64 = 60_000;
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_session_that_comes_back_is_captured_by_the_times_of_its_messages),
            CHILD,
            &json!({"history_summarizer": {"model": MODEL}}).to_string(),
        );
        return;
    }
    let start = |data| {
        KernelDaemon::start_with(StartOptions {
            data,
            harness: "pi".to_owned(),
            user_tier: true,
            ..StartOptions::default()
        })
    };
    let said = |id: &str, text: &str, at_ms: i64| json!({"id": id, "role": "user", "text": text, "created_at_ms": at_ms});
    let jobs = async |daemon: &KernelDaemon, messages: Value| {
        let offer =
            json!({"method": "memory.capture", "session_id": SESSION, "messages": messages});
        let answer = daemon.call(offer).await;
        assert_eq!(answer["state"], "accepted", "{answer}");
        answer["jobs"].as_array().unwrap().len()
    };
    let next = json!({"method": "memory.capture.next", "session_id": SESSION, "model": MODEL});
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    let counts = |status: Value| {
        ["pending", "prepared", "completed", "failed"].map(|count| status[count].as_i64().unwrap())
    };

    let first = start(None).await;
    // Capture takes what was said behind the last change of the user's file, which the test has just written.
    let written = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let written = i64::try_from(written.unwrap().as_millis()).unwrap();
    kernel::test_clock::step(60 * MINUTE_MS);
    let read = said(
        "read",
        "Always run the linter before a commit.",
        written + 20 * MINUTE_MS,
    );
    let waits = said(
        "waits",
        "Use port 4321 for staging.",
        written + 40 * MINUTE_MS,
    );
    assert_eq!(jobs(&first, json!([read])).await, 1);
    let work = first.call(next.clone()).await;
    let submit = json!({"method": "memory.capture.submit", "session_id": SESSION,
        "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)});
    assert_eq!(first.call(submit).await["state"], "processed");
    assert_eq!(jobs(&first, json!([waits])).await, 1);
    assert_eq!(counts(first.call(status.clone()).await), [1, 0, 1, 0]);

    let deleted = first.call(json!({"method": "session.delete", "session_id": SESSION}));
    assert_eq!(deleted.await, json!({"ok": true, "deleted_rows": 2}));
    assert_eq!(counts(first.call(status.clone()).await), [0; 4]);
    let store = first.memory_store().unwrap();
    let marked = store.session_deleted_at(SESSION, &[first.project_digest()]);
    let marked = marked.unwrap().expect("the delete leaves its mark");
    drop(store);
    assert!(
        marked >= written + 60 * MINUTE_MS,
        "by the daemon's clock: {marked}"
    );
    let at_the_delete = said("at", "Tag each release by hand.", marked);
    let undated =
        json!({"id": "undated", "role": "user", "text": "Name no branch after a person."});
    let later = said("later", "Name each branch after its ticket.", marked + 1);
    assert_eq!(jobs(&first, json!([read, waits])).await, 0);
    let of_each_kind = json!([waits, at_the_delete, undated, later]);
    assert_eq!(jobs(&first, of_each_kind).await, 1);

    let second = start(Some(first.shutdown_keeping_data().await)).await;
    assert_eq!(jobs(&second, json!([read, waits, at_the_delete])).await, 0);
    let last = said("last", "Cut each release on a Monday.", marked + 2);
    assert_eq!(jobs(&second, json!([read, last])).await, 1);
    assert_eq!(counts(second.call(status).await), [2, 0, 0, 0]);
    let work = second.call(next).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let texts = prompt["messages"].as_array().unwrap().iter();
    let texts: Vec<&Value> = texts.map(|message| &message["text"]).collect();
    assert_eq!(
        texts,
        [
            "Name each branch after its ticket.",
            "Cut each release on a Monday."
        ]
    );
    second.shutdown().await;
}
