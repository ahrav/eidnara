//! The host's cancelled terminal joins an admitted short unit, but not a session deletion.

use super::*;
use crate::kernel_route_fixtures::{
    commit_request, ingest_begin_request, ingest_page_request, intent,
};
use crate::kernel_routes::ingest::PageStageObserver;

async fn send(host: &DaemonHost, body: &Value) -> ResponseStream {
    watchdog(host.client.request_stream(
        host.route,
        serde_json::to_vec(body).unwrap(),
        RequestOptions::default(),
    ))
    .await
    .unwrap()
}

async fn call(host: &DaemonHost, body: &Value) -> Value {
    let reply = watchdog(host.client.request(
        host.route,
        serde_json::to_vec(body).unwrap(),
        RequestOptions::default(),
    ))
    .await
    .unwrap();
    serde_json::from_slice(&reply.body).unwrap()
}

async fn wait_until(mut reached: impl FnMut() -> bool) {
    watchdog(async {
        while !reached() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;
}

/// A stream's local cancel does not see the server terminal. Observe publication instead,
/// with the contended lock still held by the other thread through the one-second bound.
async fn cancel_on_wire(host: &mut DaemonHost, mut response: ResponseStream) {
    response.cancel().unwrap();
    let (channel, _) = tokio::time::timeout(Duration::from_secs(1), &mut host.error_published)
        .await
        .expect("the server publishes an Error within one second of Cancel")
        .unwrap();
    assert_eq!(channel, host.route.handle().channel);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_kernel_commit_leaves_the_writer_wait_without_a_receipt() {
    for sqlite_lock in [false, true] {
        let mut host =
            DaemonHost::start_with(Box::new(|| {}), default_test_config(), true, "pi").await;
        let store = host.core.kernel.kernel_store().unwrap();
        let tip = store.tip().unwrap();
        let body = commit_request(
            &host._dir.path().join("project"),
            "ses",
            "cancelled-write",
            vec![],
            vec![],
        );
        let (mut held, hold) = BlockingGate::new();
        let holder = std::thread::spawn({
            let store = Arc::clone(&store);
            move || {
                if sqlite_lock {
                    let db = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
                    db.execute_batch("BEGIN IMMEDIATE").unwrap();
                    hold();
                    db.execute_batch("ROLLBACK").unwrap();
                } else {
                    let result = store.commit(intent("writer-held-for-test"), |_| {
                        hold();
                        Err(kernel::KernelError::Fault)
                    });
                    assert_eq!(result.unwrap_err(), kernel::KernelError::Fault);
                }
            }
        });
        held.wait_entered().await;
        assert_eq!(store.writer_is_free_for_test(), sqlite_lock);
        let idle = Arc::strong_count(&store);
        let attempts = store.writer_wait_polls_for_test();
        let response = send(&host, &body).await;
        // Only the named lock is held in each arm. The counter advances after a failed
        // writer mutex acquisition or a SQLite BEGIN that actually returned BUSY.
        wait_until(|| store.writer_wait_polls_for_test() > attempts).await;
        cancel_on_wire(&mut host, response).await;
        assert_eq!(
            Arc::strong_count(&store),
            idle,
            "the terminal follows the unit's exit"
        );
        drop(held);
        holder.join().unwrap();
        assert_eq!(store.tip().unwrap(), tip, "no commit was written");

        let positive = call(&host, &body).await;
        assert_eq!(positive["state"]["kind"], "available", "{positive}");
        assert_eq!(positive["receipt"]["replayed"], false);
        assert_eq!(store.tip().unwrap(), tip + 1);
        host.stop().await;
    }
}

async fn capture_host() -> DaemonHost {
    DaemonHost::start_with(
        Box::new(|| {}),
        DaemonConfig {
            memory_auto_capture: true,
            ..default_test_config()
        },
        false,
        "pi",
    )
    .await
}

fn capture_body(host: &DaemonHost) -> Value {
    json!({"method":"memory.capture", "session_id":"ses", "project_root":host._dir.path().join("project"),
        "messages":[{"id":"source","role":"user","text":"Keep deployment notes beside the service."}]})
}

fn pending(host: &DaemonHost) -> usize {
    host.store
        .pending_memory_captures(
            &capture_key(&host._dir.path().join("project")),
            "pi",
            now_ms(),
        )
        .unwrap()
        .len()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_capture_leaves_both_gate_and_connection_waits_without_a_source() {
    for connection_locked in [false, true] {
        let mut host = capture_host().await;
        let body = capture_body(&host);
        // The holder owns one additional reference. The request must own none at its terminal.
        let idle = Arc::strong_count(&host.store) + 1;
        let mut response = None;
        // The look at the user's file asks the store as well, and no stop ends that. So the
        // connection is held only behind it, where the message is to be written.
        let before_enqueue = if connection_locked {
            let (mut reached, pause) = BlockingGate::new();
            *host.core.capture_request_before_enqueue.lock().unwrap() = Some(pause);
            response = Some(send(&host, &body).await);
            reached.wait_entered().await;
            Some(reached)
        } else {
            None
        };
        let (mut held, hold) = BlockingGate::new();
        let holder = std::thread::spawn({
            let gate = Arc::clone(&host.core.capture_commit_gate);
            let store = Arc::clone(&host.store);
            move || {
                if connection_locked {
                    store
                        .with_conn_for_test(|_| {
                            hold();
                            Ok(())
                        })
                        .unwrap();
                } else {
                    let _gate = gate.lock().unwrap();
                    hold();
                }
            }
        });
        held.wait_entered().await;
        let wait_polls = || {
            if connection_locked {
                host.store.fenced_write_wait_polls_for_test()
            } else {
                host.core
                    .capture_request_wait_polls
                    .load(std::sync::atomic::Ordering::SeqCst)
            }
        };
        let attempts = wait_polls();
        drop(before_enqueue);
        let response = match response {
            Some(response) => response,
            None => send(&host, &body).await,
        };
        wait_until(|| wait_polls() > attempts).await;
        cancel_on_wire(&mut host, response).await;
        assert_eq!(
            Arc::strong_count(&host.store),
            idle,
            "no capture worker remains"
        );
        drop(held);
        holder.join().unwrap();
        assert_eq!(pending(&host), 0);

        let accepted = call(&host, &body).await;
        assert_eq!(accepted["state"], "accepted", "{accepted}");
        assert_eq!(pending(&host), 1);
        host.stop().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_upload_page_leaves_its_staging_wait_without_staging_bytes() {
    let mut host = DaemonHost::start_with(Box::new(|| {}), default_test_config(), true, "pi").await;
    let project = host._dir.path().join("project");
    let bytes = b"a page of test data";
    let begin = ingest_begin_request(&project, "ses", "one-page", bytes, 1);
    assert_eq!(call(&host, &begin).await["state"]["kind"], "available");
    let (mut decoded, after_decode) = BlockingGate::new();
    let (waiting, tried) = oneshot::channel();
    *host.core.kernel.page_stage_observer.lock().unwrap() = Some(PageStageObserver {
        decoded: after_decode,
        waiting,
    });
    let page = ingest_page_request(&project, "ses", "one-page", 0, bytes);
    let response = send(&host, &page).await;
    decoded.wait_entered().await;
    let (mut held, hold) = BlockingGate::new();
    let holder = std::thread::spawn({
        let kernel = Arc::clone(&host.core.kernel);
        move || {
            let _guard = kernel.uploads();
            hold();
        }
    });
    held.wait_entered().await;
    drop(decoded);
    watchdog(tried).await.unwrap();
    cancel_on_wire(&mut host, response).await;
    drop(held);
    holder.join().unwrap();
    let resume = call(&host, &begin).await;
    assert_eq!(resume["received_pages"], 0, "{resume}");
    assert_eq!(resume["received_bytes"], 0, "{resume}");
    let positive = call(&host, &page).await;
    assert_eq!(positive["received_pages"], 1, "{positive}");
    assert_eq!(positive["received_bytes"], bytes.len());
    host.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_session_delete_still_finishes_after_its_gate_is_released() {
    let mut host = capture_host().await;
    let source = capture_body(&host);
    assert_eq!(call(&host, &source).await["state"], "accepted");
    assert_eq!(pending(&host), 1);
    let (mut held, hold) = BlockingGate::new();
    let holder = std::thread::spawn({
        let gate = Arc::clone(&host.core.capture_commit_gate);
        move || {
            let _gate = gate.lock().unwrap();
            hold();
        }
    });
    held.wait_entered().await;
    let idle = Arc::strong_count(&host.core);
    let response = send(
        &host,
        &json!({"method":"session.delete","session_id":"ses"}),
    )
    .await;
    wait_until(|| Arc::strong_count(&host.core) > idle).await;
    cancel_on_wire(&mut host, response).await;
    assert!(
        Arc::strong_count(&host.core) > idle,
        "the terminal did not join the deletion"
    );
    assert_eq!(pending(&host), 1, "the held gate prevents deletion yet");
    drop(held);
    holder.join().unwrap();
    wait_until(|| pending(&host) == 0).await;
    host.stop().await;
}
