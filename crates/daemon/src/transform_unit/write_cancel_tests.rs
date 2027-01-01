//! The host's cancelled terminal joins an admitted short unit, but neither a capture nor a session deletion.

use super::*;
use crate::kernel_route_fixtures::{
    commit_request, ingest_begin_request, ingest_page_request, intent,
};
use crate::kernel_routes::ingest::PageStageObserver;

/// How long a commit waits for the Kernel's writer where no Cancel comes.
const COMMIT_GIVES_UP: Duration = Duration::from_secs(5);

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
/// with the contended lock still held by the other thread until it came. A loaded host can
/// stall a thread, so no test here shows the one second that the host targets.
async fn cancel_on_wire(host: &mut DaemonHost, mut response: ResponseStream) -> PublishedError {
    let correlation = response.correlation();
    response.cancel().unwrap();
    let published = watchdog(&mut host.error_published).await.unwrap();
    assert_eq!(published.route, host.route.handle());
    assert_eq!(published.correlation, correlation);
    published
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
        let before_the_wait = Instant::now();
        let response = send(&host, &body).await;
        // Only the named lock is held in each arm. The counter advances after a failed
        // writer mutex acquisition or a SQLite BEGIN that actually returned BUSY.
        wait_until(|| store.writer_wait_polls_for_test() > attempts).await;
        cancel_on_wire(&mut host, response).await;
        // The commit's wait can end by itself, and an Error follows then too. This one came ahead of that.
        assert!(
            before_the_wait.elapsed() < COMMIT_GIVES_UP,
            "the Cancel ends the wait, and not its own time"
        );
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn kernel_commit_deadline_expires_while_sqlite_still_holds_the_writer_lock() {
    let host = DaemonHost::start_with(Box::new(|| {}), default_test_config(), true, "pi").await;
    let store = host.core.kernel.kernel_store().unwrap();
    let tip = store.tip().unwrap();
    let other = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    let mut body = commit_request(
        &host._dir.path().join("project"),
        "ses",
        "expired-before-write",
        vec![],
        vec![],
    );
    // Long enough for a loaded host to reach BEGIN, and with the reply below SQLite's five seconds.
    body["deadline_ms"] = json!(2_000);
    let attempts = store.writer_wait_polls_for_test();
    let reply = tokio::time::timeout(Duration::from_secs(4), call(&host, &body))
        .await
        .expect("the request expires without a Cancel, before SQLite's normal busy timeout");
    assert_eq!(
        reply["state"],
        json!({"kind": "unavailable", "reason": "store_busy"})
    );
    assert!(reply.get("receipt").is_none(), "{reply}");
    assert!(
        store.writer_wait_polls_for_test() > attempts,
        "BEGIN was busy"
    );
    assert!(!other.is_autocommit(), "the competing writer is still held");
    other.execute_batch("ROLLBACK").unwrap();
    assert_eq!(store.tip().unwrap(), tip);
    host.stop().await;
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

/// A harness that ends cancels what it has just handed in, by a `Cancel` or with its route. No other
/// one hands that in, so the message is stored once the wait for the gate or the store is over.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_capture_that_is_cancelled_while_it_waits_is_stored_behind_the_wait() {
    for (is_route_closed, connection_locked) in
        [(false, false), (false, true), (true, false), (true, true)]
    {
        let mut host = capture_host().await;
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
        // The work of the request holds a reference to the gate from ahead of its start to its end.
        let idle = Arc::strong_count(&host.core.capture_commit_gate);
        let body = capture_body(&host);
        let response = send(&host, &body).await;
        let (cancel, _) = watchdog(&mut host.request_seen).await.unwrap();
        wait_until(|| Arc::strong_count(&host.core.capture_commit_gate) > idle).await;
        if is_route_closed {
            watchdog(host.client.close_route(host.route)).await.unwrap();
        } else {
            cancel_on_wire(&mut host, response).await;
        }
        watchdog(cancel.cancelled()).await;
        if !connection_locked {
            assert_eq!(pending(&host), 0, "the message still waits");
        }
        drop(held);
        holder.join().unwrap();
        wait_until(|| pending(&host) == 1).await;
        host.stop().await;
    }
}

/// A request with a message of ahead of a deletion and one of behind it waits for the gate that the deletion holds, and is
/// cancelled there. Its work goes on once the deletion has let go, and stores the later message alone. Fails for a
/// deletion that ends the whole request, and for one that lets the earlier message in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_capture_cancelled_behind_a_deletion_stores_what_was_said_since() {
    let mut host = capture_host().await;
    let key = capture_key(&host._dir.path().join("project"));
    // Behind its store's delete and inside the gate, the deletion waits for this memo.
    let (mut held, hold) = BlockingGate::new();
    let holder = std::thread::spawn({
        let memo = Arc::clone(&host.core.capture_memo);
        move || {
            let _memo = memo.lock().unwrap();
            hold();
        }
    });
    held.wait_entered().await;
    let delete = json!({"method": "session.delete", "session_id": "ses"});
    let _deletion = send(&host, &delete).await;
    let marked = || {
        host.store
            .session_deleted_at("ses", std::slice::from_ref(&key))
    };
    wait_until(|| marked().unwrap().is_some()).await;
    let marked = marked().unwrap().unwrap();

    let idle = Arc::strong_count(&host.core.capture_commit_gate);
    let messages = [("ahead", marked), ("later", marked + 1)].map(|(id, at_ms)| {
        json!({"id": id, "role": "user", "text": format!("Deploy {id} on Mondays."), "created_at_ms": at_ms})
    });
    let body = json!({"method": "memory.capture", "session_id": "ses", "messages": messages});
    let response = send(&host, &body).await;
    wait_until(|| Arc::strong_count(&host.core.capture_commit_gate) > idle).await;
    cancel_on_wire(&mut host, response).await;
    assert_eq!(pending(&host), 0, "the request still waits");
    drop(held);
    holder.join().unwrap();
    wait_until(|| pending(&host) > 0).await;
    wait_until(|| Arc::strong_count(&host.core.capture_commit_gate) <= idle).await;
    let waiting = host
        .store
        .pending_memory_captures(&key, "pi", now_ms())
        .unwrap();
    let waiting: Vec<_> = waiting.iter().map(|job| &*job.message_id).collect();
    assert_eq!(waiting, ["later"]);
    host.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_upload_page_joins_the_stopped_worker_and_releases_both_permits() {
    // One arm measures the held-lock wait alone; the other deliberately keeps the stopped worker live.
    for hold_stopped_worker in [false, true] {
        let mut host =
            DaemonHost::start_with(Box::new(|| {}), default_test_config(), true, "pi").await;
        let project = host._dir.path().join("project");
        let bytes = b"a page of test data";
        let begin = ingest_begin_request(&project, "ses", "one-page", bytes, 1);
        assert_eq!(call(&host, &begin).await["state"]["kind"], "available");
        let (jobs, decode_bytes) = host.core.kernel.page_decode_semaphores_for_test();
        let permits = || (jobs.available_permits(), decode_bytes.available_permits());
        let idle = permits();
        let (mut decoded, after_decode) = BlockingGate::new();
        let (mut stopped, after_stop) = BlockingGate::new();
        let (waiting, tried) = oneshot::channel();
        *host.core.kernel.page_stage_observer.lock().unwrap() = Some(PageStageObserver {
            decoded: after_decode,
            waiting,
            stopped: hold_stopped_worker.then_some(after_stop),
        });
        let page = ingest_page_request(&project, "ses", "one-page", 0, bytes);
        let mut response = send(&host, &page).await;
        decoded.wait_entered().await;
        let reserved = permits();
        assert_eq!(reserved.0 + 1, idle.0);
        assert!(
            reserved.1 < idle.1,
            "the job holds a nonzero byte reservation"
        );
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
        let published = if hold_stopped_worker {
            let correlation = response.correlation();
            response.cancel().unwrap();
            stopped.wait_entered().await;
            assert_eq!(
                permits(),
                reserved,
                "the stopped worker still owns the page"
            );
            assert!(
                tokio::time::timeout(Duration::from_millis(100), &mut host.error_published)
                    .await
                    .is_err(),
                "the server must not publish while the stopped worker is held"
            );
            drop(stopped);
            let published = watchdog(&mut host.error_published).await.unwrap();
            assert_eq!(published.route, host.route.handle());
            assert_eq!(published.correlation, correlation);
            published
        } else {
            cancel_on_wire(&mut host, response).await
        };
        assert_eq!(
            published.page_permits, idle,
            "both reservations return before the Error"
        );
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
