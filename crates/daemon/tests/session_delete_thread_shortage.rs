//! An outside seat's probe (h78, attack, faults): the daemon's handler at a moment in which the operating system
//! gives the process no new thread.
//!
//! The fault is the test process's own soft `RLIMIT_NPROC`, lowered to 1 and raised back: every start of a thread
//! fails with `EAGAIN` meanwhile, as it does for each process of a user, a container or a service slice that has
//! reached its bound on processes and threads, and every thread the process already runs keeps running. This file
//! holds one test, so the lowered limit meets no other test of its process.
//!
//! What the test holds: behind such a moment a route deletes its session as it did before it, and the delete inside
//! the moment answers the retryable `kernel_unavailable`, retires nothing and marks no use-outcome record deleted.
//! At the commit that added this file it
//! did not. `session.delete` retires the session's captured sources under the capture commit gate, and
//! `source_capture::retire_session_pages` started its listing thread with `Scope::spawn`, which panics where the
//! start fails: the panic poisoned the gate, and every later `session.delete`, `memory.capture`, capture
//! checkpoint, capture publication and named-file record, of every session and project, panicked at the poisoned
//! lock until the daemon was started again. The first delete answered `store_unavailable`, and so did each later
//! one. `portable_gateway_thread_shortage.rs` shows the same on the shipped daemon, beside a bound gateway.
//!
//! Found by the outside seat `outside-attack-faults` (h78) of the portable memory interface campaign.

#![cfg(all(target_os = "linux", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use daemon::dispatch::PreparedOutcome;
use daemon::harness_sources::{Representation, SourcePublisher, SourceUnit};
use kernel::source_identity::{OccurrenceClass, identity_digest};
use kernel::{
    CommitIntent, Dimension, DomainSpec, ProviderEgress, ScopeSpec, ScopeTermSpec, Sensitivity,
    SessionRole, UseOutcomeSpec, served_set_digest,
};
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use serde_json::json;
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};

/// Publishes one captured message of the daemon's bound session and returns its descriptor's id.
fn capture_source(daemon: &KernelDaemon) -> String {
    let store = daemon.store();
    let project = daemon.project_digest();
    let intent = CommitIntent {
        producer: "shortage-test".to_owned(),
        operation_key: "seed".to_owned(),
        request_digest: identity_digest(b"seed"),
        actor: "test".to_owned(),
        cause: "fixture".to_owned(),
    };
    let of_project = ScopeTermSpec {
        dimension: Dimension::Project.as_str().to_owned(),
        operator: "exact".to_owned(),
        exact_value: Some(project.clone()),
        ..ScopeTermSpec::default()
    };
    let seeded = store.commit(intent, |envelope| {
        envelope.insert_domain(DomainSpec {
            domain_id: "sources".to_owned(),
            object_id: "sources-object".to_owned(),
            name: "Sources".to_owned(),
            source_kind: "fixture".to_owned(),
            source_id: "sources".to_owned(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        })?;
        envelope.insert_scope(ScopeSpec {
            scope_id: "project".to_owned(),
            object_id: "project".to_owned(),
            source_id: "project".to_owned(),
            domain_id: "sources".to_owned(),
            source_kind: "kernel_route".to_owned(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            terms: vec![of_project],
        })?;
        Ok(String::new())
    });
    seeded.expect("the domain and the scope");
    let unit = SourceUnit {
        class: OccurrenceClass::Messages,
        identity: vec![
            ("project_id", project),
            ("harness", "opencode".to_owned()),
            ("session_id", SESSION.to_owned()),
            ("message_id", "m-1".to_owned()),
            ("block_index", "0".to_owned()),
        ],
        revision: "1".to_owned(),
        representation: Representation::Text,
        text: "Use port 4321 for staging.".to_owned(),
        role: "user".to_owned(),
        not_typed: false,
        outcome: None,
    };
    let publisher = SourcePublisher {
        kernel: &store,
        domain_id: "sources",
        scope_id: Some("project"),
        egress: ProviderEgress::LocalOnly,
        sensitivity: Sensitivity::Normal,
    };
    let published = publisher.publish(&unit, 1_700_000_000_000);
    published.expect("the source is published").object_id
}

/// The commit that retired the descriptor `source`, or `None` while it is live.
fn retired_at(daemon: &KernelDaemon, source: &str) -> Option<i64> {
    let (_, states) = (daemon.store().object_states(&[source.to_owned()])).expect("its state");
    let state = states[0].as_ref().expect("the descriptor stays as history");
    state.object.invalidated_commit_seq
}

/// Records that the daemon's bound session was served an empty composition: a live use-outcome record of the
/// session, which names no decision.
fn serve(daemon: &KernelDaemon) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let spec = UseOutcomeSpec {
        project_digest: daemon.project_digest(),
        harness: "opencode".to_owned(),
        session_id: SESSION.to_owned(),
        served_set_digest: served_set_digest([]),
        composition_revision: 1,
        served_commit_seq: daemon.tip(),
        session_role: SessionRole::Primary,
        recorded_at: i64::try_from(now.expect("a clock past 1970").as_millis()).expect("the time"),
        decision_object_ids: Vec::new(),
    };
    let intent = CommitIntent {
        producer: "shortage-test".to_owned(),
        operation_key: "serve".to_owned(),
        request_digest: identity_digest(b"serve"),
        actor: "test".to_owned(),
        cause: "fixture".to_owned(),
    };
    let served =
        (daemon.store()).commit(intent, |envelope| envelope.insert_use_outcome(spec.clone()));
    served.expect("the serve is recorded");
}

/// When the bound session's one use-outcome record was marked deleted, or `None` while it is live.
fn marked_deleted_at(daemon: &KernelDaemon) -> Option<i64> {
    let served = (daemon.store()).served_set(&daemon.project_digest(), "opencode", SESSION);
    let records = served
        .expect("the served set")
        .expect("the session's record");
    assert_eq!(records.len(), 1);
    records[0].serve.deleted_at
}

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
    let options = StartOptions {
        harness: "opencode".to_owned(),
        ..StartOptions::default()
    };
    let daemon = KernelDaemon::start_with(options).await;
    // The delete ahead of the shortage leaves an idle thread of the blocking pool behind, as a running daemon
    // holds, so the next delete's work runs inside the shortage and does not wait for a thread.
    assert_eq!(delete(&daemon).await, "ok");
    let source = capture_source(&daemon);
    assert_eq!(retired_at(&daemon, &source), None);
    serve(&daemon);
    let tip = daemon.tip();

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
        let unbound = "the lowered limit refused no thread, so this run shows nothing";
        assert!(std::env::var_os("CI").is_none(), "{unbound}");
        eprintln!("{unbound}");
        return;
    }
    let started = std::thread::Builder::new().spawn(|| {});
    (started.expect("a thread starts again").join()).expect("the thread ends");
    let kept = (
        retired_at(&daemon, &source),
        marked_deleted_at(&daemon),
        daemon.tip(),
    );

    let behind = delete(&daemon).await;
    assert_eq!(
        behind, "ok",
        "a session.delete behind the shortage was not served; the delete inside the shortage answered: {inside}"
    );
    // The retryable word, where a delete that panics answers `store_unavailable`, of the step that lists.
    let refused = "kernel_unavailable: captured sources not retired: ";
    assert!(inside.starts_with(refused), "{inside}");
    // The refused delete retired nothing, marked nothing and committed nothing. Its retry retired the source and
    // marked the session's record, and one more delete commits nothing. Where the record is marked ahead of the
    // retirement, the refused delete has marked it.
    assert_eq!(kept, (None, None, tip));
    let ended = (retired_at(&daemon, &source), marked_deleted_at(&daemon));
    assert!(ended.0.is_some() && ended.1.is_some(), "{ended:?}");
    let tip = daemon.tip();
    assert_eq!(delete(&daemon).await, "ok");
    assert_eq!((retired_at(&daemon, &source), daemon.tip()), (ended.0, tip));
}
