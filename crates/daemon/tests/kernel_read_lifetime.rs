//! `kernel.read`, `kernel.chain` and `kernel.project.show` end with their request: a request cancelled while its read waits for a
//! pooled reader leaves the wait and reads nothing, and the host's `cancelled` terminal follows the end of the
//! read's work; a read of a live request waits as long as a reader takes to free and answers what it answers
//! alone; and a client's cancelled page reads leave another project's read on time.

#![cfg(unix)]

mod support;

use std::sync::mpsc;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, route_request};
use host_runtime::config::TERMINAL_CREDITS_PER_CONNECTION;
use host_runtime::ring_transport::PublishHook;
use host_runtime::wire::FrameType;
use host_runtime::{RequestOptions, RouteTarget, SendOutcome, TargetKind};
use kernel::KernelStore;
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, identity, request_json, wait_for_store};
use support::in_process_host::{Host, watchdog};
use support::kernel_daemon::{KernelDaemon, SESSION, insert_decision};

/// Decisions the in-process daemon serves: one commit of 64.
const SEEDED: i64 = 64;

async fn seeded_daemon() -> Arc<KernelDaemon> {
    let daemon = KernelDaemon::start().await;
    let operations = (0..SEEDED).map(insert_decision).collect();
    let committed = daemon.commit("seed", operations).await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    Arc::new(daemon)
}

fn page_read(daemon: &KernelDaemon) -> Value {
    read_request(daemon.project(), SESSION, "explicit_search", None)
}

fn ids_read(daemon: &KernelDaemon) -> Value {
    let mut request = page_read(daemon);
    request["object_ids"] = json!(["decision-object-3", "decision-object-7"]);
    request
}

fn lookup(daemon: &KernelDaemon) -> Value {
    let mut request = route_request("kernel.chain", SESSION, daemon.project());
    request["ids"] = json!(["decision-object-3", "decision-object-7"]);
    request
}

/// `read` at the store's tip, so its first wait for a reader is that of its rows, not of the tip.
fn at_tip(read: fn(&KernelDaemon) -> Value) -> impl Fn(&KernelDaemon) -> Value {
    move |daemon| {
        let mut request = read(daemon);
        request["as_of"] = json!(daemon.tip());
        request
    }
}

/// A gated page read, whose first wait for a reader is the gate's.
fn gated_page_read(daemon: &KernelDaemon) -> Value {
    let mut request = page_read(daemon);
    request["gated"] = json!(true);
    request
}

/// Holds every pooled reader of `store` on a thread of its own until the returned sender sends or drops.
fn hold_readers(store: Arc<KernelStore>) -> (mpsc::Sender<()>, std::thread::JoinHandle<()>) {
    let (held_tx, held) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        store.with_readers_held_for_test(|| {
            held_tx.send(()).unwrap();
            let _ = released.recv();
        });
    });
    held.recv().unwrap();
    (release, holder)
}

/// A host whose publish hook records each routed terminal (a response, a stream's end or an error) with how many
/// owners `store` had at that moment.
async fn counting_host(
    daemon: &Arc<KernelDaemon>,
    store: Weak<KernelStore>,
) -> (Host, Arc<Mutex<Vec<(FrameType, usize)>>>) {
    let owners = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&owners);
    let hook: PublishHook = Arc::new(move |kind, channel, _, _| {
        let terminal = matches!(
            kind,
            FrameType::Response | FrameType::StreamEnd | FrameType::Error
        );
        if terminal && channel != 0 {
            recorded.lock().unwrap().push((kind, store.strong_count()));
        }
    });
    (Host::start(Arc::clone(daemon), Some(hook)).await, owners)
}

/// R1, R3: with every reader held, the request `body_of` builds is cancelled while its read waits for a reader.
/// The read ends within a second of the cancel, while the readers are still held and so having read nothing, and
/// the request's one terminal, an error (the host's cancel arm sends it as `cancelled`), is published after the
/// read's work has let go of the store. The work owns a handle to the store while it runs, so the store's owners
/// at the terminal show whether the work had ended. A wait that ended at a time bound in place of the signal (the
/// lookup's former 5 s) misses the second.
async fn cancelled_while_it_waits(body_of: impl Fn(&KernelDaemon) -> Value) {
    cancelled_behind(body_of, |daemon| {
        let (release, holder) = hold_readers(daemon.store());
        Box::new(move || {
            release.send(()).unwrap();
            holder.join().unwrap();
        })
    })
    .await;
}

/// [`cancelled_while_it_waits`] behind what `hold` puts in the read's way; `hold` returns its release.
async fn cancelled_behind(
    body_of: impl Fn(&KernelDaemon) -> Value,
    hold: impl FnOnce(&KernelDaemon) -> Box<dyn FnOnce()>,
) {
    cancelled_on(None, body_of, hold).await;
}

/// [`cancelled_behind`] on a route that names `principal`.
async fn cancelled_on(
    principal: Option<&str>,
    body_of: impl Fn(&KernelDaemon) -> Value,
    hold: impl FnOnce(&KernelDaemon) -> Box<dyn FnOnce()>,
) {
    let daemon = seeded_daemon().await;
    let store = daemon.store();
    let weak = Arc::downgrade(&store);
    let (host, terminals) = counting_host(&daemon, weak.clone()).await;
    let body = serde_json::to_vec(&body_of(&daemon)).unwrap();
    let mut route = host.route;
    if principal.is_some() {
        let mut identity = route_identity(daemon.project(), "test", SESSION);
        identity.principal = principal.map(str::to_owned);
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        route = host.client.open_route(target, identity).await.unwrap();
    }
    let release = hold(&daemon);
    drop(store);
    let idle = weak.strong_count();
    let mut response = watchdog(
        host.client
            .request_stream(route, body, RequestOptions::default()),
    )
    .await
    .unwrap();
    watchdog(async {
        while weak.strong_count() == idle {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;
    // Time for the work to come to its wait, which polls each millisecond. Nothing here shows that it got there: on a
    // host that held it back for so long the cancel finds it ahead of the wait.
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(weak.strong_count() > idle, "the work owns the store");
    let cancelled = Instant::now();
    response.cancel().unwrap();
    let (kind, owners) = watchdog(async {
        loop {
            if let Some((kind, owners)) = terminals.lock().unwrap().first() {
                break (*kind, *owners);
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;
    let settled = cancelled.elapsed();
    assert_eq!(kind, FrameType::Error, "the request's terminal is an error");
    assert_eq!(
        owners, idle,
        "the cancelled terminal is published after the work let go of the store"
    );
    assert!(
        settled < Duration::from_secs(1),
        "the read left its wait {settled:?} after the cancel"
    );
    release();
    // A terminal published behind the cancelled one, as by a handler whose answer the host did not drop, lands here.
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        terminals.lock().unwrap().len(),
        1,
        "one terminal for the request"
    );
    host.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_page_read_cancelled_while_it_waits_for_a_held_reader_ends_before_its_terminal() {
    cancelled_while_it_waits(page_read).await;
}

/// The page's first wait is its chunk read's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_page_read_at_the_tip_cancelled_while_its_chunk_waits_ends_before_its_terminal() {
    cancelled_while_it_waits(at_tip(page_read)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_by_ids_cancelled_while_it_waits_for_a_held_reader_ends_before_its_terminal() {
    cancelled_while_it_waits(ids_read).await;
}

/// The read's first wait is that of its statement by ids.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_by_ids_at_the_tip_cancelled_while_its_rows_wait_ends_before_its_terminal() {
    cancelled_while_it_waits(at_tip(ids_read)).await;
}

/// The read's first wait is its gate's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_gated_read_cancelled_while_its_gate_waits_ends_before_its_terminal() {
    cancelled_while_it_waits(gated_page_read).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_lookup_cancelled_while_it_waits_for_a_held_reader_ends_before_its_terminal() {
    cancelled_while_it_waits(lookup).await;
}

/// Each route runs its store work as one unit of its request's runner, and a live read answers `available`; a
/// gated read on a store with no consumer answers at its gate, inside one unit. A route that waited on
/// the kernel's budget but ran its work, or its gate, beside the runner submits no unit.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_read_route_runs_its_work_as_one_unit_of_its_request() {
    let daemon = seeded_daemon().await;
    for (route, body, state) in [
        ("page", page_read(&daemon), json!({"kind": "available"})),
        ("ids", ids_read(&daemon), json!({"kind": "available"})),
        ("chain", lookup(&daemon), json!({"kind": "available"})),
        ("show", count(&daemon), json!({"kind": "available"})),
        (
            "export",
            route_request("kernel.project.export", SESSION, daemon.project()),
            json!({"kind": "available"}),
        ),
        (
            "gated",
            gated_page_read(&daemon),
            json!({"kind": "unavailable", "reason": "no_required_consumer"}),
        ),
    ] {
        let (outcome, units) = daemon.outcome_observed(body, false).await;
        let daemon::dispatch::PreparedOutcome::Response(output) = outcome else {
            panic!("{route}: the read answered no response");
        };
        let mut bytes = Vec::new();
        output.measure().unwrap().write_to(&mut bytes).unwrap();
        let answer: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(answer["state"], state, "{route}: {answer}");
        assert_eq!(units, 1, "{route}: the work is one unit of the request");
    }
    // When `projector` is caught up, the gate check and page read count as one unit.
    let store = daemon.store();
    let intent = kernel::CommitIntent {
        producer: "lifetime-test".to_owned(),
        operation_key: "register-projector".to_owned(),
        request_digest: "a".repeat(64),
        actor: "test".to_owned(),
        cause: "proof".to_owned(),
    };
    let registered = store
        .commit(intent, |envelope| {
            envelope.register_outbox_consumer("projector", 1)?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    store
        .acknowledge_outbox("projector", registered, 1)
        .unwrap();
    drop(store);
    let (outcome, units) = daemon
        .outcome_observed(gated_page_read(&daemon), false)
        .await;
    let daemon::dispatch::PreparedOutcome::Response(output) = outcome else {
        panic!("the served gated read answered no response");
    };
    let mut bytes = Vec::new();
    output.measure().unwrap().write_to(&mut bytes).unwrap();
    let answer: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(answer["state"], json!({"kind": "available"}), "{answer}");
    assert_eq!(
        answer["rows"].as_array().map(Vec::len),
        Some(SEEDED as usize)
    );
    assert_eq!(
        units, 1,
        "a served gated read runs its gate and its page as one unit"
    );
}

/// R4: a read of a live request is not refused for how long it waits. With every reader held for longer than a
/// second, a page, a read by ids and a lookup wait past a second, then answer the bytes each answers alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_live_read_waits_past_a_second_for_a_held_reader_and_answers_as_alone() {
    const HELD: Duration = Duration::from_millis(1_500);
    let daemon = seeded_daemon().await;
    let host = Host::start(Arc::clone(&daemon), None).await;
    for (route, body) in [
        ("page", page_read(&daemon)),
        ("ids", ids_read(&daemon)),
        ("chain", lookup(&daemon)),
    ] {
        let body = serde_json::to_vec(&body).unwrap();
        let alone = watchdog(host.client.request(
            host.route,
            body.clone(),
            RequestOptions::default(),
        ))
        .await
        .unwrap()
        .body;
        let answered: Value = serde_json::from_slice(&alone).unwrap();
        assert_eq!(
            answered["state"]["kind"], "available",
            "{route}: {answered}"
        );
        let served = match route {
            "chain" => answered["chains"].as_array().map(Vec::len),
            _ => answered["rows"].as_array().map(Vec::len),
        };
        let expected = if route == "page" { SEEDED as usize } else { 2 };
        assert_eq!(served, Some(expected), "{route}: {answered}");
        if route == "chain" {
            let chains = answered["chains"].as_array().unwrap();
            for (entry, id) in chains
                .iter()
                .zip(["decision-object-3", "decision-object-7"])
            {
                assert_eq!(entry["state"], "resolved", "{route}: {answered}");
                assert_eq!(entry["head_id"], id, "{route}: {answered}");
            }
        }
        // The lookup's former bound on its reader wait was 5 s: held for 7 s from the start of its work, a lookup
        // that kept that bound gives up inside the hold unless it reaches its wait over 2 s late.
        let held = if route == "chain" {
            Duration::from_secs(7)
        } else {
            HELD
        };
        let (release, holder) = hold_readers(daemon.store());
        // The hold's clock starts once the read's work owns the store, so a wait that ended at a bound of its own
        // inside the hold would end before the release however late the read reached that wait.
        let store = Arc::downgrade(&daemon.store());
        let idle = store.strong_count();
        let released = std::thread::spawn(move || {
            while store.strong_count() == idle {
                std::thread::sleep(Duration::from_millis(1));
            }
            std::thread::sleep(held);
            release.send(()).unwrap();
        });
        let started = Instant::now();
        let waited = watchdog(
            host.client
                .request(host.route, body, RequestOptions::default()),
        )
        .await
        .unwrap()
        .body;
        assert!(
            started.elapsed() >= held,
            "{route}: the read answered after {:?}, inside the hold",
            started.elapsed()
        );
        assert_eq!(
            waited, alone,
            "{route}: the read answers the bytes it answers alone"
        );
        released.join().unwrap();
        holder.join().unwrap();
    }
    host.stop().await;
}

/// Rows of the first project in the flood test, committed 256 to a request.
const FLOOD_ROWS: i64 = 8_192;
/// Page reads the first client sends, one at a time, each with a 1 ms limit.
const FLOOD_READS: usize = 512;
/// The session of the second client's route.
const READER: &str = "reader";
/// The kernel's pooled readers (`READ_POOL_SIZE` of `kernel::open`).
const POOLED_READERS: u32 = 2;

/// O2.3: one client's page reads at a 1 ms request limit do not stall another client's read of another project.
/// The fixture's first project holds 8,192 rows and the second one; after 512 page reads of the first project,
/// each given up at 1 ms, the second client's read of its one row ends within the time it took before them plus
/// 250 ms. A cancelled read that went on reading would hold the two pooled readers for the length of every
/// page it was asked for.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn page_reads_given_up_at_a_millisecond_leave_another_projects_read_on_time() {
    let fixture = FixtureProcess::start();
    let first_project = fixture.root().join("project");
    let other_project = fixture.root().join("other");
    std::fs::create_dir_all(&first_project).unwrap();
    std::fs::create_dir_all(&other_project).unwrap();
    let flooding = fixture.client().await;
    let flooding_route = fixture
        .open_route(&flooding, "context", TargetKind::ToolProvider, SESSION)
        .await;
    let reading = fixture.client().await;
    let mut other = identity(fixture.root(), "opencode", READER);
    other.project_root = other_project.clone();
    let reading_route = reading
        .open_route(
            host_runtime::RouteTarget {
                module_id: "context".to_owned(),
                kind: TargetKind::ToolProvider,
            },
            other,
        )
        .await
        .unwrap();
    wait_for_store(&flooding, flooding_route, SESSION).await;
    for start in (0..FLOOD_ROWS).step_by(256) {
        let operations = (start..start + 256).map(insert_decision).collect();
        let committed = request_json(
            &flooding,
            flooding_route,
            commit_request(
                &first_project,
                SESSION,
                &format!("flood-{start}"),
                operations,
                vec![],
            ),
        )
        .await;
        assert_eq!(committed["state"]["kind"], "available", "{committed}");
    }
    let committed = request_json(
        &reading,
        reading_route,
        commit_request(
            &other_project,
            READER,
            "other",
            vec![insert_decision(FLOOD_ROWS)],
            vec![],
        ),
    )
    .await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    let one_row = serde_json::to_vec(&read_request(
        &other_project,
        READER,
        "explicit_search",
        None,
    ))
    .unwrap();
    let timed_read = || async {
        let started = Instant::now();
        let response = reading
            .request(reading_route, one_row.clone(), RequestOptions::default())
            .await
            .unwrap();
        let read: Value = serde_json::from_slice(&response.body).unwrap();
        assert_eq!(read["rows"].as_array().map(Vec::len), Some(1), "{read}");
        started.elapsed()
    };
    timed_read().await;
    let before = timed_read().await;
    let page = serde_json::to_vec(&read_request(
        &first_project,
        SESSION,
        "explicit_search",
        None,
    ))
    .unwrap();
    // The page read the flood repeats, timed alone and whole (its reads, encoding and transfer): an upper bound on how
    // long a cancelled read that went on reading would hold a reader.
    let started = Instant::now();
    let full = request_json(
        &flooding,
        flooding_route,
        serde_json::from_slice(&page).unwrap(),
    )
    .await;
    let page_cost = started.elapsed();
    assert_eq!(full["rows"].as_array().map(Vec::len), Some(8_192));
    let (mut answered, mut unknown, mut refused, mut unsent) = (0u32, 0u32, 0u32, 0u32);
    let flooded = Instant::now();
    for _ in 0..FLOOD_READS {
        let given_up = flooding
            .request(
                flooding_route,
                page.clone(),
                RequestOptions {
                    timeout: Duration::from_millis(1),
                    ..RequestOptions::default()
                },
            )
            .await;
        match given_up.map_err(|error| error.outcome()) {
            Ok(_) => answered += 1,
            Err(SendOutcome::OutcomeUnknown) => unknown += 1,
            Err(SendOutcome::Terminal) => refused += 1,
            Err(SendOutcome::NotSent) => unsent += 1,
        }
    }
    let flood_time = flooded.elapsed();
    let counts = format!(
        "answered {answered}, outcome unknown {unknown}, refused {refused}, not sent {unsent} in {flood_time:?}"
    );
    let sent = answered + unknown;
    assert!(
        sent as usize >= FLOOD_READS / 2,
        "fewer than half the page reads reached the transport: {counts}"
    );
    // The load estimate charges a full page round trip to each read answered or of unknown outcome, so it bounds
    // the readers' backlog from above.
    assert!(
        page_cost * sent / POOLED_READERS > flood_time + Duration::from_millis(250)
            && page_cost * TERMINAL_CREDITS_PER_CONNECTION as u32 / POOLED_READERS
                > Duration::from_millis(250),
        "a page read takes {page_cost:?}; {counts}"
    );
    let after = timed_read().await;
    assert!(
        after <= before + Duration::from_millis(250),
        "the other project's read took {after:?} after the flood, {before:?} before it"
    );
    drop(reading);
    drop(flooding);
    fixture.shutdown();
}

#[path = "../../kernel/tests/support/wal_recovery_lock.rs"]
mod wal_recovery_lock;

/// With both readers free, a read with no `as_of` is cancelled while its first statement, the tip's, waits at a WAL
/// recovery lock. As in [`cancelled_while_it_waits`] it ends within a second of the cancel, while the lock still
/// stands, and its one terminal follows the end of its work. A tip read on the plain reader waits in SQLite's busy
/// handler, which asks no budget, and ends five seconds in.
async fn cancelled_at_a_recovery_lock(body_of: impl Fn(&KernelDaemon) -> Value) {
    cancelled_behind(body_of, |daemon| {
        let root = daemon.data_home().join("eidnara/context/kernel");
        let lock = wal_recovery_lock::WalRecoveryLock::hold(&root);
        Box::new(move || lock.release())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_page_read_cancelled_while_its_tip_waits_at_a_busy_lock_ends_before_its_terminal() {
    cancelled_at_a_recovery_lock(page_read).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_by_ids_cancelled_while_its_tip_waits_at_a_busy_lock_ends_before_its_terminal() {
    cancelled_at_a_recovery_lock(ids_read).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_gated_read_cancelled_while_its_gate_waits_at_a_busy_lock_ends_before_its_terminal() {
    cancelled_at_a_recovery_lock(gated_page_read).await;
}

fn count(daemon: &KernelDaemon) -> Value {
    route_request("kernel.project.show", SESSION, daemon.project())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_count_cancelled_while_it_waits_for_a_held_reader_ends_before_its_terminal() {
    cancelled_while_it_waits(count).await;
}

/// The count for one person reads the Memory Store too, whose one connection another call holds here while the Kernel's
/// readers are free. Rejects a count that waits for it beyond its request.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_persons_count_cancelled_while_the_memory_store_is_held_ends_before_its_terminal() {
    let own = |daemon: &KernelDaemon| {
        let mut count = count(daemon);
        count["own"] = json!(true);
        count
    };
    cancelled_on(Some("alice"), own, |daemon| {
        let store = daemon.memory_store().expect("an open Memory Store");
        let (held, holds) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            let hold = |_: &storage::GuardedConn<'_>| {
                held.send(()).unwrap();
                let _ = released.recv_timeout(Duration::from_secs(20));
                Ok(())
            };
            store.with_conn_for_test(hold).unwrap();
        });
        holds.recv().unwrap();
        Box::new(move || {
            release.send(()).unwrap();
            holder.join().unwrap();
        })
    })
    .await;
}
