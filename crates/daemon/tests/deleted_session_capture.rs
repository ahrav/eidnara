//! A `memory.capture` request that the host has admitted before its session's deletion, and that the daemon reads
//! only after it, stores nothing of the deleted session.

#![cfg(unix)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use host_runtime::inbound_copy_gate::{INLINE_COPY_MAX_BYTES, hold_inbound_copies_of_len};
use serde_json::{Value, json};
use support::direct_host::request_json;
use support::in_process_host::{Host, watchdog};
use support::kernel_daemon::{KernelDaemon, SESSION};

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
