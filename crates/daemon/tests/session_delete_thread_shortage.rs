//! An outside seat's probe (h78, attack, faults): the daemon's handler at a moment in which the operating system
//! gives the process no new thread.
//!
//! The fault is the test process's own soft `RLIMIT_NPROC`, lowered to 1 and raised back: every start of a thread
//! fails with `EAGAIN` meanwhile, as it does for each process of a user, a container or a service slice that has
//! reached its bound on processes and threads, and every thread the process already runs keeps running. This file
//! holds one test, so the lowered limit meets no other test of its process.
//!
//! What the test holds: behind such a moment a route deletes its session as it did before it. At the commit that
//! added this file it did not. `session.delete` retires the session's captured sources under the capture commit
//! gate, and `source_capture::retire_session_pages` starts its listing thread with `Scope::spawn`, which panics
//! where the start fails: the panic poisons the gate, and every later `session.delete`, `memory.capture`, capture
//! checkpoint, capture publication and named-file record, of every session and project, panics at the poisoned
//! lock until the daemon is started again. The first delete answers `store_unavailable`, and so does each later
//! one. `portable_gateway_thread_shortage.rs` shows the same on the shipped daemon, beside a bound gateway.
//!
//! Found by the outside seat `outside-attack-faults` (h78) of the portable memory interface campaign.

#![cfg(all(target_os = "linux", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use daemon::dispatch::PreparedOutcome;
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use serde_json::json;
use support::kernel_daemon::{KernelDaemon, SESSION};

/// The answer of a `session.delete` of the daemon's bound session: `ok`, or what it said instead.
async fn delete(daemon: &KernelDaemon) -> String {
    let request = json!({"method": "session.delete", "session_id": SESSION});
    match daemon.outcome(request).await {
        PreparedOutcome::Response(output) => {
            let answer = output.json_for_test().expect("a JSON answer");
            if answer["ok"] == true {
                "ok".to_owned()
            } else {
                answer.to_string()
            }
        }
        PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
        PreparedOutcome::Streamed => "a stream".to_owned(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_session_delete_behind_a_moment_with_no_new_thread_is_served() {
    let daemon = KernelDaemon::start().await;
    // The delete ahead of the shortage leaves an idle thread of the blocking pool behind, as a running daemon
    // holds, so the next delete's work runs inside the shortage and does not wait for a thread.
    assert_eq!(delete(&daemon).await, "ok");

    let whole = getrlimit(Resource::Nproc);
    let short = Rlimit {
        current: Some(1),
        maximum: whole.maximum,
    };
    setrlimit(Resource::Nproc, short).expect("the soft limit lowers");
    let refused = std::thread::Builder::new().spawn(|| {}).is_err();
    let inside = delete(&daemon).await;
    setrlimit(Resource::Nproc, whole).expect("the soft limit rises back");
    if !refused {
        // The limit does not bind a process of root or one that holds CAP_SYS_RESOURCE or CAP_SYS_ADMIN.
        eprintln!("the lowered limit refused no thread, so this run shows nothing");
        return;
    }
    let started = std::thread::Builder::new().spawn(|| {});
    (started.expect("a thread starts again").join()).expect("the thread ends");

    let behind = delete(&daemon).await;
    assert_eq!(
        behind, "ok",
        "a session.delete behind the shortage was not served; the delete inside the shortage answered: {inside}"
    );
    // The retryable word, where a delete that panics answers `store_unavailable`.
    assert!(inside.starts_with("kernel_unavailable: "), "{inside}");
}
