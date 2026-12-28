//! The dispatcher fences correlations and invokes each handler at most once.
//! The dispatcher orders streams and lets the first terminal settle each race.

mod support;

use std::collections::HashSet;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use host_runtime::{ResourceDeclaration, RouteClass, StaticComposite};
use support::raw_client::{
    FLAGS_INTERACTIVE, FLAGS_PURE_HEADER, RawClient, RawFrame, TY_CANCEL, TY_ERROR, TY_GOODBYE,
    TY_REQUEST, TY_RESPONSE, TY_STREAM_DATA, TY_STREAM_END, control_response_violation,
};
use support::{CompositeTestHost, LINKED_MODULE_ID, TestHost, mode_body};

const BUDGET: Duration = Duration::from_secs(5);
const ROOT: &str = "/workspace/project";
const PANIC_CHILD_ENV: &str = "EIDNARA_HOST_PANIC_REDACTION_CHILD";
const REDACTED_PANIC_DIAGNOSTIC: &str = "eidnara-host handler callback panicked (details redacted)";

#[tokio::test]
async fn a_unary_request_dispatches_once_with_one_matching_terminal() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "unary")
        .await
        .expect("route");

    let corr = client.next_corr();
    let body = support::echo_body("hello-host");
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, channel, epoch, corr, &body)
        .await
        .expect("send request");

    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(frame.channel, channel, "terminals echo their channel");
    assert_eq!(frame.epoch, epoch, "terminals echo their epoch");
    assert_eq!(frame.corr, corr, "terminals echo their correlation");
    assert_eq!(frame.body, body, "the opaque body round-trips unchanged");
    assert_eq!(host.handler.dispatch_count(), 1);

    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "exactly one terminal per correlation"
    );

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn an_empty_body_request_dispatches_and_settles() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "empty")
        .await
        .expect("route");

    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, channel, epoch, corr, &[])
        .await
        .expect("send empty request");

    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(frame.corr, corr);
    assert!(frame.body.is_empty(), "the empty body echoes back empty");
    assert_eq!(host.handler.dispatch_count(), 1);

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn an_application_error_is_a_terminal_for_its_correlation_only() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "errors")
        .await
        .expect("route");

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({
                "mode": "error",
                "code": "store_unavailable",
                "message": "storage still opening"
            })),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.ty, TY_ERROR);
    assert_eq!(frame.error_code(), "store_unavailable");

    // The transport stays connected and the next request succeeds.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &support::echo_body("still-alive"),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(frame.corr, corr);

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn streams_are_ordered_and_end_with_exactly_one_terminal() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "stream")
        .await
        .expect("route");

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "stream", "items": 5})),
        )
        .await
        .expect("send");

    let mut items = Vec::new();
    let terminal = loop {
        let frame = client.frame_within(BUDGET).await.expect("stream frame");
        assert_eq!(frame.corr, corr);
        assert_eq!(frame.channel, channel);
        assert_eq!(frame.epoch, epoch);
        match frame.ty {
            TY_STREAM_DATA => items.push(frame.json()["item"].as_u64().expect("item index")),
            _ => break frame,
        }
    };

    assert_eq!(items, vec![0, 1, 2, 3, 4], "stream items must stay ordered");
    assert_eq!(terminal.ty, TY_STREAM_END);
    assert!(terminal.body.is_empty(), "StreamEnd carries no body");
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "nothing may follow the stream terminal"
    );

    host.shutdown_gracefully().await;
}

/// Each generation owns its correlation namespace.
/// Correlations strictly increase within a generation.
#[tokio::test]
async fn correlation_namespaces_are_per_generation_and_strictly_increasing() {
    let host = TestHost::start().await;

    // Two generations may both use correlation 1 without colliding.
    let mut first = host.client().await;
    let mut second = host.client().await;
    let (first_channel, first_epoch) = first
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "generation-a")
        .await
        .expect("route a");
    let (second_channel, second_epoch) = second
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "generation-b")
        .await
        .expect("route b");

    // route_open consumes correlation 1 on each generation.
    // Terminals remain scoped to their generation when both generations reuse a correlation.
    let first_corr = first.next_corr();
    first
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            first_channel,
            first_epoch,
            first_corr,
            &support::echo_body("from-a"),
        )
        .await
        .expect("send a");
    let second_corr = second.next_corr();
    second
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            second_channel,
            second_epoch,
            second_corr,
            &support::echo_body("from-b"),
        )
        .await
        .expect("send b");
    assert_eq!(
        first_corr, second_corr,
        "the fixture must exercise the same numeric correlation on both"
    );

    let a = first.frame_within(BUDGET).await.expect("terminal a");
    let b = second.frame_within(BUDGET).await.expect("terminal b");
    assert_eq!(a.body, support::echo_body("from-a"));
    assert_eq!(b.body, support::echo_body("from-b"));

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn a_non_increasing_correlation_closes_the_generation_before_dispatch() {
    for reuse in ["repeat", "lower"] {
        let host = TestHost::start().await;
        let mut client = host.client().await;
        let (channel, epoch) = client
            .route_open(LINKED_MODULE_ID, ROOT, "opencode", "watermark")
            .await
            .expect("route");

        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &support::echo_body("first"),
            )
            .await
            .expect("send first");
        let frame = client.frame_within(BUDGET).await.expect("terminal");
        assert_eq!(frame.corr, corr);
        let dispatches = host.handler.dispatch_count();

        let violating = if reuse == "repeat" { corr } else { corr - 1 };
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                violating,
                &support::echo_body("duplicate"),
            )
            .await
            .expect("send violating");

        assert!(
            client
                .drain_until_close(Duration::from_secs(2))
                .await
                .is_empty(),
            "{reuse}: a watermark violation must not produce a terminal"
        );
        assert!(
            client.closed_within(Duration::from_secs(2)).await,
            "{reuse}: the generation must close"
        );
        assert_eq!(
            host.handler.dispatch_count(),
            dispatches,
            "{reuse}: the duplicate must never dispatch"
        );

        host.shutdown_gracefully().await;
    }
}

#[tokio::test]
async fn an_unknown_route_is_refused_with_zero_dispatch() {
    let host = TestHost::start().await;
    let mut client = host.client().await;

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            4242,
            7,
            corr,
            &support::echo_body("nowhere"),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.error_code(), "unknown_channel");
    assert_eq!(host.handler.dispatch_count(), 0);

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn saturated_request_capacity_returns_server_busy_without_dispatch() {
    let host = TestHost::start_with(|config| {
        config.limits.max_pending_requests = 1;
    })
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "busy")
        .await
        .expect("route");

    // The never-completing request exhausts the sole pending slot.
    let holding = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            holding,
            &mode_body(serde_json::json!({"mode": "hang"})),
        )
        .await
        .expect("send holding");

    // The handler holds the pending slot before cancellation.
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() == 0 {
        assert!(tokio::time::Instant::now() < deadline, "handler never ran");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let dispatches = host.handler.dispatch_count();

    let rejected = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            rejected,
            &support::echo_body("overflow"),
        )
        .await
        .expect("send overflow");
    let (skipped, frame) = client
        .frames_until_corr(rejected, BUDGET)
        .await
        .expect("busy terminal");
    assert!(skipped.is_empty());
    assert_eq!(frame.error_code(), "server_busy");
    assert_eq!(
        host.handler.dispatch_count(),
        dispatches,
        "server_busy must prove no handler dispatch"
    );

    host.shutdown_gracefully().await;
}

/// Cancel and completion race on one settlement object; exactly one terminal may reach the wire.
/// Cancel and completion race on one settlement object; exactly one terminal may reach the wire.
#[tokio::test]
async fn cancel_and_completion_settle_exactly_once() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "cancel")
        .await
        .expect("route");

    // Cancel wins: the handler waits for cancellation before returning.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "await_cancel"})),
        )
        .await
        .expect("send");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() == 0 {
        assert!(tokio::time::Instant::now() < deadline, "handler never ran");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    client
        .send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, corr, &[])
        .await
        .expect("cancel");

    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(
        frame.error_code(),
        "cancelled",
        "cancellation won the arbiter"
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "the handler's late completion must not settle a second time"
    );

    // Completion wins: a late Cancel against a settled correlation is a no-op.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &support::echo_body("fast"),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.ty, TY_RESPONSE);
    client
        .send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, corr, &[])
        .await
        .expect("late cancel");
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "a late Cancel must be an idempotent no-op"
    );

    // A Cancel for an unknown correlation is a no-op, and the connection survives.
    client
        .send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, 99_999, &[])
        .await
        .expect("unknown cancel");
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &support::echo_body("after"),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn simultaneous_cancel_and_completion_still_emit_one_terminal() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "race")
        .await
        .expect("route");

    for iteration in 0..20 {
        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &mode_body(serde_json::json!({"mode": "await_completion"})),
            )
            .await
            .expect("send raced request");
        let expected_dispatches = iteration + 1;
        let deadline = tokio::time::Instant::now() + BUDGET;
        while host.handler.dispatch_count() < expected_dispatches {
            assert!(tokio::time::Instant::now() < deadline, "handler never ran");
            tokio::time::sleep(Duration::from_millis(1)).await;
        }

        let release = async {
            tokio::task::yield_now().await;
            host.handler.release_completion();
        };
        let cancel = client.send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, corr, &[]);
        let (_, sent) = tokio::join!(release, cancel);
        sent.expect("send cancel");

        let frame = client.frame_within(BUDGET).await.expect("one terminal");
        assert_eq!(frame.corr, corr);
        assert!(matches!(frame.ty, TY_RESPONSE | TY_ERROR));
        assert!(
            tokio::time::timeout(Duration::from_millis(20), client.expect_frame())
                .await
                .is_err(),
            "iteration {iteration} emitted a duplicate terminal"
        );
    }

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn cancelling_a_stream_stops_it_with_one_terminal() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "stream-cancel")
        .await
        .expect("route");

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "stream_then_hang", "items": 2})),
        )
        .await
        .expect("send");

    let mut seen = 0;
    while seen < 2 {
        let frame = client.frame_within(BUDGET).await.expect("stream item");
        assert_eq!(frame.ty, TY_STREAM_DATA);
        assert_eq!(frame.corr, corr);
        seen += 1;
    }
    client
        .send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, corr, &[])
        .await
        .expect("cancel");

    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "cancelled");
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "no frame may follow the selected terminal"
    );

    host.shutdown_gracefully().await;
}

/// A request-handler panic is correlation-local and redacted.
#[tokio::test]
async fn a_handler_panic_maps_to_one_redacted_internal_error() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "panic")
        .await
        .expect("route");

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "panic"})),
        )
        .await
        .expect("send");

    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "internal_error");
    let rendered = String::from_utf8_lossy(&frame.body);
    let canary = String::from_utf8_lossy(support::CANARY_BODY);
    assert!(
        !rendered.contains(canary.as_ref()),
        "the panic payload must not reach the wire: {rendered}"
    );

    // The route and connection survive; an unrelated request still completes.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &support::echo_body("after-panic"),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(frame.corr, corr);

    host.shutdown_gracefully().await;
}

#[test]
fn handler_panic_payload_is_redacted_from_process_stderr() {
    assert_panic_payload_is_redacted_from_process_stderr("panic");
}

/// A panic on the blocking thread of request work reaches stderr only as the redacted
/// diagnostic, like a panic on the handler's own poll.
#[test]
fn blocking_work_panic_payload_is_redacted_from_process_stderr() {
    assert_panic_payload_is_redacted_from_process_stderr("blocking_panic");
}

const PANIC_CHILD_END: &str = "the last report of the child that panics";

/// Re-runs this binary as the child that panics in `mode`, then inspects its stderr.
fn assert_panic_payload_is_redacted_from_process_stderr(mode: &str) {
    use std::io::BufRead as _;
    use std::process::Stdio;

    let mut child = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", "panic_redaction_subprocess_child", "--nocapture"])
        .env(PANIC_CHILD_ENV, mode)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run panic redaction subprocess");
    // The diagnostic is a report of the log's writer, and a process that ends drops a report that is still queued.
    // The child stays until its last report is read here, and the writer's queue keeps the diagnostic ahead of it.
    let mut log = std::io::BufReader::new(child.stderr.take().expect("the child's stderr"));
    let mut stderr = String::new();
    while !stderr.ends_with(&format!("{PANIC_CHILD_END}\n")) {
        if log
            .read_line(&mut stderr)
            .expect("the child's stderr is text")
            == 0
        {
            break;
        }
    }
    // `wait_with_output` closes the child's standard input first.
    let output = child.wait_with_output().expect("the child ends");
    assert!(
        output.status.success(),
        "subprocess failed:\nstdout={}\nstderr={stderr}",
        String::from_utf8_lossy(&output.stdout),
    );
    assert!(
        stderr.contains(REDACTED_PANIC_DIAGNOSTIC),
        "fixed redacted diagnostic missing: {stderr}"
    );
    assert!(
        !stderr.contains(String::from_utf8_lossy(support::CANARY_BODY).as_ref()),
        "handler panic payload reached stderr: {stderr}"
    );
    assert!(
        stderr.contains("UNRELATED-PANIC-CANARY"),
        "unrelated panic did not chain to the prior hook: {stderr}"
    );
}

#[tokio::test]
async fn panic_redaction_subprocess_child() {
    let Some(mode) = std::env::var_os(PANIC_CHILD_ENV) else {
        return;
    };
    // The child's own bound: its parent reads until the last report below or the child's end.
    std::thread::spawn(|| {
        std::thread::sleep(4 * BUDGET);
        std::process::exit(1);
    });
    let mode = mode.to_string_lossy().into_owned();
    std::panic::set_hook(Box::new(|info| eprintln!("prior panic hook: {info}")));

    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "panic-stderr")
        .await
        .expect("route");
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": mode})),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.error_code(), "internal_error");
    host.shutdown_gracefully().await;

    let _ = std::panic::catch_unwind(|| panic!("UNRELATED-PANIC-CANARY"));
    // The process stays until its parent has read this report: an exit drops what the writer has still queued.
    host_runtime::reportln!("{PANIC_CHILD_END}");
    let _ = std::io::stdin().read_line(&mut String::new());
}

/// Releases the held blocking closures when dropped, so a failed assertion cannot leave a
/// blocking thread waiting through the host's shutdown.
struct ReleaseOnDrop<'h>(&'h support::TestHandler);

impl Drop for ReleaseOnDrop<'_> {
    fn drop(&mut self) {
        self.0.release_blocking();
    }
}

/// Sends a request in `mode` on a fresh route and waits until its closure has started on the
/// blocking thread as the `expected_started`th; returns the client, the route, and the
/// request correlation.
async fn start_held_blocking_work(
    host: &TestHost,
    session: &str,
    mode: &str,
    expected_started: usize,
) -> (RawClient, u16, u32, u64) {
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", session)
        .await
        .expect("route");
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": mode})),
        )
        .await
        .expect("send");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.blocking_started() < expected_started {
        assert!(
            tokio::time::Instant::now() < deadline,
            "blocking work never started"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    (client, channel, epoch, corr)
}

/// Cancelling a request whose blocking work is held settles nothing until that work
/// finishes; the captured charge is released exactly once, by the work.
#[tokio::test]
async fn cancel_waits_for_the_request_blocking_work() {
    let host = TestHost::start().await;
    let release = ReleaseOnDrop(&host.handler);
    let (mut client, channel, epoch, corr) =
        start_held_blocking_work(&host, "cancel-held", "blocking_hold", 1).await;

    client
        .send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, corr, &[])
        .await
        .expect("cancel");
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "the cancellation settled while the blocking work was still held"
    );
    assert_eq!(host.handler.blocking_charges_released(), 0);
    drop(release);

    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "cancelled");
    assert_eq!(
        host.handler.blocking_charges_released(),
        1,
        "the work released its charge once"
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "the finished work must not settle a second time"
    );

    // The route still serves.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "echo"})),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(frame.corr, corr);
    host.shutdown_gracefully().await;
}

/// Closing a route whose request holds blocking work runs route-gone only after that work
/// finishes; the request settles as cancelled and the charge is released exactly once.
#[tokio::test]
async fn route_close_waits_for_the_request_blocking_work() {
    let host = TestHost::start().await;
    let release = ReleaseOnDrop(&host.handler);
    let (mut client, channel, epoch, corr) =
        start_held_blocking_work(&host, "close-held", "blocking_hold", 1).await;

    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
        .await
        .expect("route goodbye");
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "the closed route's request settled while its blocking work was still held"
    );
    assert!(
        host.handler.route_gones().is_empty(),
        "route-gone ran while the blocking work was still held"
    );
    assert_eq!(host.handler.blocking_charges_released(), 0);
    drop(release);

    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("terminal for the closed route's work");
    assert_eq!(frame.error_code(), "cancelled");
    await_route_gone_once(&host, channel).await;
    assert_eq!(host.handler.blocking_charges_released(), 1);
    host.shutdown_gracefully().await;
}

/// A handler can answer before its blocking work finishes.
/// Route close still waits for that work.
#[tokio::test]
async fn route_close_waits_for_blocking_work_the_handler_did_not_await() {
    let host = TestHost::start().await;
    let release = ReleaseOnDrop(&host.handler);
    let (mut client, channel, epoch, corr) =
        start_held_blocking_work(&host, "close-detached", "blocking_detached", 1).await;
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(
        frame.ty, TY_RESPONSE,
        "the handler answered without waiting"
    );
    assert_eq!(host.handler.blocking_charges_released(), 0);

    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
        .await
        .expect("route goodbye");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        host.handler.route_gones().is_empty(),
        "route-gone ran while the detached blocking work was still held"
    );
    drop(release);

    await_route_gone_once(&host, channel).await;
    assert_eq!(host.handler.blocking_charges_released(), 1);
    host.shutdown_gracefully().await;
}

/// A panic inside the blocking work reports through the request as the handler's internal
/// error and releases the charge the closure held; the process-level redaction is checked by
/// the subprocess test.
#[tokio::test]
async fn a_blocking_work_panic_settles_as_one_internal_error() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "blocking-panic")
        .await
        .expect("route");
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "blocking_panic"})),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "internal_error");
    assert!(
        tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
            .await
            .is_err(),
        "one terminal"
    );
    assert_eq!(
        host.handler.blocking_charges_released(),
        1,
        "the unwinding closure released its charge once"
    );
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn oversized_handler_output_cannot_corrupt_framing() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "output-limits")
        .await
        .expect("route");

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "oversize_response"})),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("bounded terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "internal_error");

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "oversize_stream"})),
        )
        .await
        .expect("send");
    // An oversized stream item settles the request with an error terminal; a later unary response cannot reach the client.
    // The handler's later unary response loses to the error terminal that settled the correlation.
    // The client cannot observe a truncated-but-successful stream.
    let frame = client.frame_within(BUDGET).await.expect("bounded terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "internal_error");

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn concurrent_handler_output_is_reserved_before_allocation() {
    let host = TestHost::start_with(|config| {
        // The cached catalog reduces the resident budget at startup.
        // 64 KiB of headroom keeps the egress budget at its one-frame floor.
        config.limits.max_resident_bytes = host_runtime::config::MIN_RESIDENT_BYTES + 64 * 1024;
    })
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "egress")
        .await
        .expect("route");

    let mut corrs = Vec::new();
    for _ in 0..2 {
        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &mode_body(serde_json::json!({
                    "mode": "reserve_then_await_completion",
                    "bytes": 40 * 1024 * 1024
                })),
            )
            .await
            .expect("send large response request");
        corrs.push(corr);
    }

    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() < 2 || host.handler.output_reservation_count() < 1 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "handlers did not start"
        );
        tokio::task::yield_now().await;
    }
    assert_eq!(
        host.handler.output_reservation_count(),
        1,
        "the egress budget cannot reserve two 40 MiB handler buffers"
    );

    host.handler.release_completion();
    let first = client
        .frame_within(Duration::from_secs(30))
        .await
        .expect("first large response");
    assert_eq!(first.ty, TY_RESPONSE);
    corrs.retain(|corr| *corr != first.corr);

    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.output_reservation_count() < 2 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "second reservation stayed blocked after the first body flushed"
        );
        tokio::task::yield_now().await;
    }
    host.handler.release_completion();
    let second = client
        .frame_within(Duration::from_secs(30))
        .await
        .expect("second large response");
    assert_eq!(second.ty, TY_RESPONSE);
    corrs.retain(|corr| *corr != second.corr);
    assert!(corrs.is_empty());

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn egress_budget_deadline_retires_the_generation() {
    let host = TestHost::start_with(|config| {
        config.limits.max_resident_bytes = host_runtime::config::MIN_RESIDENT_BYTES + 64 * 1024;
        config.timing.frame_deadline = Duration::from_millis(100);
    })
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "egress-deadline")
        .await
        .expect("route");

    for _ in 0..2 {
        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &mode_body(serde_json::json!({
                    "mode": "reserve_then_await_completion",
                    "bytes": 40 * 1024 * 1024
                })),
            )
            .await
            .expect("send large response request");
    }

    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() < 2 || host.handler.output_reservation_count() < 1 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "handlers did not start"
        );
        tokio::task::yield_now().await;
    }
    assert!(
        client.closed_within(BUDGET).await,
        "the blocked second reservation must retire the generation"
    );

    host.shutdown_gracefully().await;
}

/// A semantic channel-0 rejection encodes from the terminal reserve, so it settles while a
/// maximum response holds every ordinary egress byte.
#[tokio::test]
async fn a_control_rejection_settles_while_ordinary_egress_is_exhausted() {
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_millis(300);
    })
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "egress-hold")
        .await
        .expect("route");
    hold_egress_budget(&host, &mut client, (channel, epoch)).await;

    let rejected = client
        .control(&serde_json::json!({"op": "nope"}))
        .await
        .expect("send unsupported control");
    let (skipped, frame) = client
        .frames_until_corr(rejected, Duration::from_secs(2))
        .await
        .expect("the rejection terminal must not wait for ordinary egress");
    assert!(skipped.is_empty(), "the held response must not settle");
    assert_eq!(frame.ty, TY_ERROR);
    assert_eq!(frame.error_code(), "unsupported_operation");

    host.handler.release_completion();
    host.shutdown_gracefully().await;
}

/// Bytes of each answer a client is owed while it stands still: two of them fill the 8 MiB class
/// of its ring, and ten hold the shared egress budget of one largest frame.
const OWED_ANSWER_BYTES: u64 = 6 * 1024 * 1024;

/// Answers a client asks for before it stands still: more than its ring and the egress budget
/// take together, so the rest wait on the budget ahead of any later charge.
const OWED_ANSWERS: usize = 16;

/// Opens a route on `client` and asks for [`OWED_ANSWERS`] answers of [`OWED_ANSWER_BYTES`]
/// without reading them, then lets the handlers send. On a host with no reservation before it,
/// returns once at least two answers have landed in the client's ring, others hold the egress
/// budget, and every handler has asked for its reservation while fewer are granted, so the rest of
/// the client's charges wait on the budget ahead of any later charge. Returned are the calls'
/// correlations, and the instant the handlers were let send, before which no answer stood
/// unwritten.
async fn owe_answers_unread(
    host: &TestHost,
    client: &mut RawClient,
    session: &str,
) -> (Vec<u64>, tokio::time::Instant) {
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", session)
        .await
        .expect("route");
    let mut corrs = Vec::with_capacity(OWED_ANSWERS);
    for _ in 0..OWED_ANSWERS {
        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &mode_body(serde_json::json!({
                    "mode": "reserve_then_await_completion",
                    "bytes": OWED_ANSWER_BYTES
                })),
            )
            .await
            .expect("send a large answer's request");
        corrs.push(corr);
    }
    // Both waits below share this bound, and the second takes nearly all the time. Beside the file's other tests on one
    // CPU they take 5.3 to 7.2 s at eight test threads and 10.3 to 11.2 s at sixteen. The test of a client that pauses has
    // a tighter limit, its stall bound of 8 s from the release, which it asserts itself.
    let deadline = tokio::time::Instant::now() + 3 * BUDGET;
    while host.handler.output_reservation_count() < 10 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the egress budget takes ten answers"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let released = tokio::time::Instant::now();
    for _ in 0..OWED_ANSWERS {
        host.handler.release_completion();
    }
    // Two answers publish into the client's ring and return their bytes to two more charges.
    while host.handler.output_reservation_count() < 12
        || host.handler.output_ask_count() < OWED_ANSWERS
    {
        assert!(
            tokio::time::Instant::now() < deadline,
            "every handler asks, and the client's ring takes two answers"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(
        host.handler.output_reservation_count() < OWED_ANSWERS,
        "a charge of the still client waits on the egress budget"
    );
    (corrs, released)
}

/// Opens a route of `client` for [`send_echo`]. A route opens on channel 0, whose answer is charged
/// to the egress budget too, so a test opens its routes before any client holds that budget.
async fn open(client: &mut RawClient, session: &str) -> (u16, u32) {
    client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", session)
        .await
        .expect("route")
}

/// Has one handler on `client`'s route reserve the whole egress budget and wait: `bytes +
/// HEADER_LEN` equals `EGRESS_RESERVED_BYTES`, so ordinary egress is empty. Returns the call's
/// correlation once the reservation is granted; `release_completion` lets the handler send.
async fn hold_egress_budget(
    host: &TestHost,
    client: &mut RawClient,
    (channel, epoch): (u16, u32),
) -> u64 {
    // Read ahead of the request: the count is the host's, and its next rise is this reservation's,
    // since no other waits.
    let granted = host.handler.output_reservation_count();
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({
                "mode": "reserve_then_await_completion",
                "bytes": 64 * 1024 * 1024
            })),
        )
        .await
        .expect("send maximum response request");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    while host.handler.output_reservation_count() <= granted {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the maximum reservation never landed"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    corr
}

/// Sends one echo request on `route` of `client`.
async fn send_echo(client: &mut RawClient, (channel, epoch): (u16, u32)) -> u64 {
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &support::echo_body("beside"),
        )
        .await
        .expect("send echo");
    corr
}

/// E1, E2: beside a client that stands still with more answers owed than its ring takes, another
/// client's answer arrives within the stall bound and one retirement, the still client is closed,
/// and the other's connection stands and is served again. The frame deadline is far past the
/// bound, so a host that retires at the frame deadline alone fails here, and one that closes the
/// waiter fails on its second answer.
#[tokio::test]
async fn a_client_standing_still_with_answers_owed_is_closed_while_another_is_served() {
    beside_a_still_client(false).await;
}

/// E1 for a channel-0 answer: a `catalog.list` beside the still client waits on the egress budget
/// by the same record as a handler's answer, and is answered within the bound and one
/// retirement. A catalog answer whose wait went unrecorded waits out the frame deadline here.
#[tokio::test]
async fn a_catalog_read_beside_a_still_client_is_answered_within_the_bound() {
    beside_a_still_client(true).await;
}

/// The other client asks a `catalog.list` when `catalog`, else an echo, beside a still client.
async fn beside_a_still_client(catalog: bool) {
    let bound = Duration::from_millis(300);
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_secs(20);
        config.timing.stall_bound = bound;
    })
    .await;
    let mut still = host.client().await;
    let mut other = host.client().await;
    let beside = open(&mut other, "beside").await;
    owe_answers_unread(&host, &mut still, "still").await;

    let asked = tokio::time::Instant::now();
    let corr = if catalog {
        other
            .control(&serde_json::json!({"op": "catalog.list"}))
            .await
            .expect("send catalog.list")
    } else {
        send_echo(&mut other, beside).await
    };
    let (_, answer) = other
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("the other client's answer arrives");
    let waited = asked.elapsed();
    assert_eq!(answer.ty, TY_RESPONSE);
    assert!(
        waited < bound + Duration::from_secs(1),
        "the answer waited {waited:?} behind the still client, past the bound and its margin"
    );
    // The still client reads what its ring held, and then the end of its connection.
    let mut answered = 0;
    let closed = loop {
        match still.frame_within(BUDGET).await {
            Ok(frame) => answered += usize::from(frame.ty == TY_RESPONSE),
            Err(error) => break !error.starts_with("timed out"),
        }
    };
    assert!(closed, "the client that holds the budget unread is closed");
    assert!(
        answered < OWED_ANSWERS,
        "the closed client had {answered} answers"
    );

    let route = open(&mut other, "again").await;
    let again = send_echo(&mut other, route).await;
    let (_, answer) = other
        .frames_until_corr(again, BUDGET)
        .await
        .expect("the other client's connection stands");
    assert_eq!(answer.ty, TY_RESPONSE);

    host.shutdown_gracefully().await;
}

/// E2: a client that stands still with only its own answers waiting on the egress budget keeps
/// its connection past the stall bound and then reads every answer. A host that recorded a
/// handler's wait under another id than its writer's reads those waits as another connection's
/// and closes the client here.
#[tokio::test]
async fn a_still_client_with_only_its_own_answers_waiting_is_not_closed() {
    let bound = Duration::from_millis(300);
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_secs(20);
        config.timing.stall_bound = bound;
    })
    .await;
    // Writer ids count from zero in a process: an idle client first, so the still client's is not
    // the id a host that recorded waits under a constant would happen to use.
    let _idle = host.client().await;
    let mut still = host.client().await;
    owe_answers_unread(&host, &mut still, "still").await;
    tokio::time::sleep(bound * 4).await;
    let mut answered = 0;
    while answered < OWED_ANSWERS {
        let frame = still
            .frame_within(BUDGET)
            .await
            .expect("the still client keeps its connection and every answer");
        answered += usize::from(frame.ty == TY_RESPONSE);
    }
    host.shutdown_gracefully().await;
}

/// Behind a row of clients that stand still, each with more answers owed than its ring takes, another client's answer
/// waits for one stall bound after the other, longer than the frame deadline, and is served: its own peer reads, and only
/// the others hold its bytes. A host that bounds this wait by the frame deadline closes the client that reads, or serves
/// it early, once the still clients' own waits have run out.
///
/// Every handler holds its answer back until each client has asked. Bytes that are reserved and unsent stall nobody, so
/// the first stall bound begins behind the last ask. The asks themselves wait no longer than the host's bound on that
/// wait, eighteen seconds with this timing (`HostTiming::budget_wait`), which leaves the asks thirteen seconds.
#[tokio::test]
async fn a_client_behind_a_row_of_still_ones_waits_past_the_frame_deadline_and_is_served() {
    const STILL: usize = 6;
    let bound = Duration::from_secs(1);
    let frame_deadline = Duration::from_secs(3);
    let within = Duration::from_secs(30);
    // The first five are closed one bound after the other before the last one's answers have their bytes.
    let one_after_the_other = bound * 5;
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = frame_deadline;
        config.timing.stall_bound = bound;
    })
    .await;
    let mut other = host.client().await;
    let beside = open(&mut other, "beside").await;
    let mut still = Vec::new();
    for index in 0..STILL {
        let mut client = host.client().await;
        let route = open(&mut client, &format!("still-{index}")).await;
        still.push((client, route));
    }
    for (index, (client, (channel, epoch))) in still.iter_mut().enumerate() {
        for _ in 0..OWED_ANSWERS {
            let corr = client.next_corr();
            let body = mode_body(serde_json::json!({
                "mode": "reserve_then_await_completion",
                "bytes": OWED_ANSWER_BYTES
            }));
            client
                .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, *channel, *epoch, corr, &body)
                .await
                .expect("send a large answer's request");
        }
        // The charges of one client stand ahead of those of the next.
        let deadline = tokio::time::Instant::now() + within;
        while host.handler.output_ask_count() < (index + 1) * OWED_ANSWERS {
            assert!(
                tokio::time::Instant::now() < deadline,
                "every handler of client {index} asks"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    let corr = send_echo(&mut other, beside).await;
    // The echo's handler counts itself and asks for its bytes in one poll on this one-thread runtime, so its charge waits
    // behind all the others once it is counted.
    let deadline = tokio::time::Instant::now() + within;
    while host.handler.dispatch_count() <= STILL * OWED_ANSWERS {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the other client's handler asks"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let sent = tokio::time::Instant::now();
    for _ in 0..STILL * OWED_ANSWERS {
        host.handler.release_completion();
    }
    let (_, answer) = other
        .frames_until_corr(corr, within)
        .await
        .expect("the client that reads keeps its connection and is answered");
    let waited = sent.elapsed();
    assert_eq!(answer.ty, TY_RESPONSE);
    assert!(
        waited >= one_after_the_other,
        "the answer came after {waited:?}, so it did not wait for one still client after the other"
    );
    let again = send_echo(&mut other, beside).await;
    let (_, answer) = other
        .frames_until_corr(again, within)
        .await
        .expect("the connection stands");
    assert_eq!(answer.ty, TY_RESPONSE);

    drop(still);
    host.shutdown_gracefully().await;
}

/// The rule ages frames that a writer holds, so bytes a handler has reserved and not yet sent
/// retire nobody: behind a reservation of the whole egress budget another client's answer waits
/// past the stall bound, and it arrives once the handler sends, with both connections standing. A
/// host that counts a connection whose handler holds a reservation as a holder closes it here.
#[tokio::test]
async fn an_unsent_reservation_past_the_stall_bound_retires_nobody() {
    let bound = Duration::from_millis(300);
    let within = Duration::from_secs(30);
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_secs(20);
        config.timing.stall_bound = bound;
    })
    .await;
    let mut holder = host.client().await;
    let mut other = host.client().await;
    let beside = open(&mut other, "beside").await;
    let route = open(&mut holder, "holder").await;
    let held = hold_egress_budget(&host, &mut holder, route).await;

    let corr = send_echo(&mut other, beside).await;
    // The echo's handler counts itself and asks for its bytes in one poll on this one-thread
    // runtime, so its charge waits once it is counted.
    let deadline = tokio::time::Instant::now() + within;
    while host.handler.dispatch_count() < 2 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the other client's handler asks"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let early = other.frame_within(bound * 4).await;
    assert!(
        matches!(&early, Err(error) if error.starts_with("timed out")),
        "the other answer waits behind the reservation: {early:?}"
    );
    host.handler.release_completion();
    for (client, corr) in [(&mut holder, held), (&mut other, corr)] {
        let (_, answer) = client
            .frames_until_corr(corr, within)
            .await
            .expect("each connection stands and is answered once the handler sends");
        assert_eq!(answer.ty, TY_RESPONSE);
    }
    host.shutdown_gracefully().await;
}

/// E3: a client that stops reading for less than the stall bound, while another client's answer
/// waits behind its own, keeps its connection and every call, and the other answer is served
/// after them. A host that retired a reader at a pause shorter than the bound, or on a clock
/// that reads only the wait, fails here.
#[tokio::test]
async fn a_client_that_pauses_for_less_than_the_bound_keeps_every_call() {
    let bound = BUDGET + Duration::from_secs(3);
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_secs(20);
        config.timing.stall_bound = bound;
    })
    .await;
    let mut slow = host.client().await;
    let mut other = host.client().await;
    let beside = open(&mut other, "beside").await;
    let again = open(&mut slow, "again").await;
    let (owed, released) = owe_answers_unread(&host, &mut slow, "slow").await;
    let mut owed: HashSet<u64> = owed.into_iter().collect();

    let corr = send_echo(&mut other, beside).await;
    // The pause: the slow client reads nothing for a time under the bound.
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        released.elapsed() < bound,
        "the pause stays under the bound"
    );
    assert!(
        other
            .frame_within(Duration::from_millis(100))
            .await
            .is_err(),
        "the other answer waits behind the paused client's own"
    );

    while !owed.is_empty() {
        let frame = slow
            .frame_within(BUDGET)
            .await
            .expect("every owed answer arrives");
        assert_eq!(frame.ty, TY_RESPONSE, "each call is answered: {frame:?}");
        assert!(owed.remove(&frame.corr), "one answer for each call");
    }
    let (_, answer) = other
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("the other client's answer follows");
    assert_eq!(answer.ty, TY_RESPONSE);
    let again = send_echo(&mut slow, again).await;
    let (_, answer) = slow
        .frames_until_corr(again, BUDGET)
        .await
        .expect("the paused client's connection stands");
    assert_eq!(answer.ty, TY_RESPONSE);

    host.shutdown_gracefully().await;
}

/// E4: `host.shutdown` is answered while a reservation holds every byte of the ordinary egress
/// budget, which this rule does not retire. A shutdown answer charged to the egress budget waits
/// behind the reservation and fails here.
#[tokio::test]
async fn host_shutdown_is_answered_while_the_egress_budget_is_spent() {
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_secs(20);
    })
    .await;
    let mut holder = host.client().await;
    let (channel, epoch) = holder
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "egress-hold")
        .await
        .expect("route");
    hold_egress_budget(&host, &mut holder, (channel, epoch)).await;

    let mut stopper = host.client().await;
    let stop = stopper
        .control(&serde_json::json!({"op": "host.shutdown"}))
        .await
        .expect("send shutdown");
    let (_, response) = stopper
        .frames_until_corr(stop, Duration::from_secs(2))
        .await
        .expect("the shutdown answer does not wait for ordinary egress");
    assert_eq!(response.ty, TY_RESPONSE);
    assert_eq!(response.json()["op"], "host.shutdown");

    host.handler.release_completion();
    host.shutdown().await.expect("the host stops");
}

/// E4 at the second place that writes the answer: a `host.shutdown` that finds the stop committed
/// is answered while a handler holds a reservation of every egress byte through blocking work.
/// The stop's drain cancels a handler that waits, as the one of the test above, and frees its
/// reservation, so only work it cannot cancel keeps the budget spent behind the commit; the drain
/// waits for that work before it fences the read loops, so the second request is read. A refused
/// `route.open` behind the first answer shows that the answer's write hook ran, which sets the
/// drain and commits the stop in one call, so the second request takes the committed branch. A
/// committed request's answer charged to the egress budget waits for the blocking work and fails
/// here.
#[tokio::test]
async fn a_committed_host_shutdown_is_answered_while_blocking_work_holds_the_egress_budget() {
    let host = TestHost::start().await;
    let release = ReleaseOnDrop(&host.handler);
    let _holder = start_held_blocking_work(&host, "egress-hold", "blocking_hold_egress", 1).await;

    let mut first = host.client().await;
    let mut second = host.client().await;
    let shutdown = serde_json::json!({"op": "host.shutdown"});
    for (requester, client) in [("first", &mut first), ("second", &mut second)] {
        let stop = client.control(&shutdown).await.expect("send shutdown");
        let (_, response) = client
            .frames_until_corr(stop, Duration::from_secs(2))
            .await
            .unwrap_or_else(|error| {
                panic!("the {requester} shutdown answer waits for ordinary egress: {error}")
            });
        assert_eq!(response.ty, TY_RESPONSE);
        assert_eq!(response.json()["op"], "host.shutdown");
        assert_eq!(
            client
                .route_open(LINKED_MODULE_ID, ROOT, "opencode", "behind-the-commit")
                .await,
            Err("target_unavailable".to_owned()),
            "the write hook of the {requester} answer's stop has run"
        );
    }

    drop(release);
    host.shutdown().await.expect("the host stops");
}

/// Leaves `client`, which then reads nothing, with an answer of the whole egress budget that its writer cannot publish:
/// its bridge holds the first such answer, its ring the second, and each reservation is granted once the answer before
/// it is out of the way. The connection opened behind the last one takes turns of this one-thread runtime in which that
/// answer's handler sends, and is returned with the client's route.
async fn leave_an_answer_unread(
    host: &TestHost,
    client: &mut RawClient,
) -> (RawClient, (u16, u32)) {
    let route = open(client, "still").await;
    let filled = host.handler.output_fill_count();
    for _ in 0..3 {
        hold_egress_budget(host, client, route).await;
        host.handler.release_completion();
    }
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    while host.handler.output_fill_count() < filled + 3 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the third answer was never filled"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    (host.client().await, route)
}

/// Sends an echo on `route` of a client that reads nothing and returns once the host has dispatched it: the connection
/// stands, and what the client sent ahead of the echo has been taken up. The host reads one connection's requests in
/// order, and this one-thread runtime polls the task of an earlier one first.
async fn echo_is_dispatched(host: &TestHost, client: &mut RawClient, route: (u16, u32)) {
    let dispatched = host.handler.dispatch_count();
    send_echo(client, route).await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while host.handler.dispatch_count() == dispatched {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the still client's request is dispatched"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

/// Reads a client that [`leave_an_answer_unread`] left still, once its host has ended, to its close: it was retired with
/// a frame unwritten. A writer that got everything out ends with the third answer and the host's `Goodbye`.
async fn assert_retired_unread(still: &mut RawClient) {
    let mut answers = 0;
    let closed = loop {
        match still.frame_within(Duration::from_secs(30)).await {
            Ok(frame) => {
                assert_ne!(frame.ty, TY_GOODBYE, "the still client was not retired");
                answers += usize::from(frame.ty == TY_RESPONSE);
            }
            Err(error) => break error,
        }
    };
    assert!(!closed.starts_with("timed out"), "{closed}");
    assert!(answers < 3, "{answers} answers got through");
}

/// A `host.shutdown` beside a client that stands still, behind which no other connection waits, ends the host inside its
/// shutdown deadline: the drain is a wait of its own, and the still client is retired at the stall bound. A drain that
/// waits for that client as for one that reads ends in `ShutdownDeadlineExpired`.
#[tokio::test]
async fn a_requested_stop_beside_a_still_client_ends_with_nobody_else_waiting() {
    stopped_beside_a_still_client(true).await;
}

/// The same for a stop by a signal, which no connection asks for.
#[tokio::test]
async fn a_signalled_stop_beside_a_still_client_ends_with_nobody_else_waiting() {
    stopped_beside_a_still_client(false).await;
}

/// A still client whose unread answer is past the stall bound as the stop comes is retired at once. A drain that counts a
/// frame's age from its own start holds the host for a whole bound more, past the shutdown deadline set here.
#[tokio::test]
async fn a_stop_retires_a_client_that_is_past_the_bound_already_at_once() {
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_secs(40);
        config.timing.shutdown_deadline = Duration::from_secs(8);
        config.timing.stall_bound = Duration::from_secs(10);
    })
    .await;
    let mut still = host.client().await;
    let (_other, route) = leave_an_answer_unread(&host, &mut still).await;
    tokio::time::sleep(Duration::from_secs(11)).await;
    echo_is_dispatched(&host, &mut still, route).await;
    let ended = host.shutdown().await;
    assert!(ended.is_ok(), "the host ends in {ended:?}");
    assert_retired_unread(&mut still).await;
}

/// A client that stands still owns the shutdown attempt, its answer behind one it has not read, and another client's stop
/// waits on that attempt as a signal starts the drain. The drain retires the owner, and the stop that waited takes the
/// attempt and is answered once, ahead of the host's `Goodbye`. A drain that ends waiting stops loses that answer.
#[tokio::test]
async fn a_waiting_stop_is_answered_once_the_drain_retires_the_still_client_it_waits_on() {
    let within = Duration::from_secs(30);
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = within;
        config.timing.shutdown_deadline = Duration::from_secs(10);
        config.timing.stall_bound = Duration::from_millis(300);
    })
    .await;
    let shutdown = serde_json::json!({"op": "host.shutdown"});
    let mut still = host.client().await;
    let (mut other, route) = leave_an_answer_unread(&host, &mut still).await;
    still.control(&shutdown).await.expect("send the first stop");
    echo_is_dispatched(&host, &mut still, route).await;
    let stop = other.control(&shutdown).await.expect("send a stop");
    let unknown = other
        .control(&serde_json::json!({"op": "no.such.operation"}))
        .await
        .expect("send an unknown operation");
    let (ahead, _) = other
        .frames_until_corr(unknown, within)
        .await
        .expect("the unknown operation is answered");
    assert!(ahead.is_empty(), "the second stop waits: {ahead:?}");

    let ended = tokio::spawn(host.shutdown());
    let rest = other.drain_until_close(within).await;
    let rest: Vec<_> = rest.iter().map(|frame| (frame.ty, frame.corr)).collect();
    assert_eq!(rest, [(TY_RESPONSE, stop), (TY_GOODBYE, 0)]);
    let ended = ended.await.expect("the shutdown joins");
    assert!(ended.is_ok(), "the host ends in {ended:?}");
    assert_retired_unread(&mut still).await;
}

async fn stopped_beside_a_still_client(requested: bool) {
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = Duration::from_secs(30);
        config.timing.shutdown_deadline = Duration::from_secs(10);
        config.timing.stall_bound = Duration::from_millis(300);
    })
    .await;
    let mut still = host.client().await;
    let (mut stopper, _) = leave_an_answer_unread(&host, &mut still).await;
    let ended = if requested {
        let stop = stopper
            .control(&serde_json::json!({"op": "host.shutdown"}))
            .await
            .expect("send shutdown");
        let (_, answer) = stopper
            .frames_until_corr(stop, Duration::from_secs(10))
            .await
            .expect("the stop is answered");
        assert_eq!(answer.ty, TY_RESPONSE);
        assert_eq!(control_response_violation(&answer), None);
        host.ended().await
    } else {
        host.shutdown().await
    };
    assert!(ended.is_ok(), "the host ends in {ended:?}");
    assert_retired_unread(&mut still).await;
}

/// The drain holds each frame to its own age: a client that had left answers unread as the stop began, more than its ring
/// takes, and reads them inside the stall bound, reads every one and then the host's `Goodbye`. A drain that closes
/// whoever holds bytes as it begins loses the answers that had not reached the ring.
#[tokio::test]
async fn a_client_that_reads_inside_the_bound_keeps_every_answer_through_the_drain() {
    let published = Arc::new(AtomicUsize::new(0));
    let hook: host_runtime::ring_transport::PublishHook = {
        let published = Arc::clone(&published);
        Arc::new(move |ty, channel, _, _| {
            if ty as u8 == TY_RESPONSE && channel != 0 {
                published.fetch_add(1, Ordering::SeqCst);
            }
        })
    };
    let host = TestHost::try_start_with_publish_hook(
        support::TestHandler::new(),
        |config| {
            config.timing.frame_deadline = Duration::from_secs(30);
            config.timing.shutdown_deadline = Duration::from_secs(18);
            config.timing.stall_bound = Duration::from_secs(12);
        },
        Some(hook),
    )
    .await
    .expect("host must publish");
    let publication = host.publication_path();
    let mut slow = host.client().await;
    // The bridge and the ring take at most 12 of these, one for each of the 11 blocks that hold a MiB.
    let (channel, epoch) = open(&mut slow, "slow").await;
    let mut owed = HashSet::new();
    for _ in 0..OWED_ANSWERS {
        host.handler.release_completion();
        let corr = slow.next_corr();
        let body = mode_body(serde_json::json!({
            "mode": "reserve_then_await_completion",
            "bytes": 1000 * 1024
        }));
        slow.send_frame(TY_REQUEST, FLAGS_INTERACTIVE, channel, epoch, corr, &body)
            .await
            .expect("send an answer's request");
        owed.insert(corr);
    }
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while host.handler.output_reservation_count() < OWED_ANSWERS {
        assert!(
            tokio::time::Instant::now() < deadline,
            "every handler gets its bytes"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let _other = host.client().await;
    let ended = tokio::spawn(host.shutdown());
    // The drain removes the publication behind the start of its wait.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while publication
        .try_exists()
        .expect("the publication's path reads")
    {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the drain removes the publication"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let reached = published.load(Ordering::SeqCst);
    assert!(reached < OWED_ANSWERS, "all {reached} answers fit the ring");
    while !owed.is_empty() {
        let frame = slow
            .frame_within(Duration::from_secs(10))
            .await
            .unwrap_or_else(|error| panic!("{} answers are lost: {error}", owed.len()));
        assert_eq!(
            (frame.ty, frame.channel, frame.epoch),
            (TY_RESPONSE, channel, epoch)
        );
        assert!(owed.remove(&frame.corr), "one answer for each call");
    }
    let last = slow.frame_within(Duration::from_secs(10)).await;
    let last = last.map(|frame| (frame.ty, frame.channel));
    assert_eq!(last, Ok((TY_GOODBYE, 0)));
    let ended = ended.await.expect("the shutdown joins");
    assert!(ended.is_ok(), "the host ends in {ended:?}");
    assert_eq!(published.load(Ordering::SeqCst), OWED_ANSWERS);
}

/// A `host.shutdown` takes its permit from its own connection's bound: a client that stands still with `catalog.list`
/// requests holds every pending permit of the host, so another client's unknown operation is refused `server_busy`, and
/// that client's stop is answered with success and ends the host. A stop admitted under the general permits is refused
/// too.
#[tokio::test]
async fn a_stop_is_answered_while_a_still_client_holds_every_pending_permit() {
    let within = Duration::from_secs(30);
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = within;
        config.timing.shutdown_deadline = Duration::from_secs(10);
    })
    .await;
    let mut still = host.client().await;
    let mut other = host.client().await;
    let deadline = tokio::time::Instant::now() + within;
    loop {
        // Fewer in one go than the 32 refusals behind which the still client's own connection closes.
        for _ in 0..4 {
            still
                .control(&serde_json::json!({"op": "catalog.list"}))
                .await
                .expect("send catalog.list");
        }
        let unknown = other
            .control(&serde_json::json!({"op": "no.such.operation"}))
            .await
            .expect("send an unknown operation");
        let (_, answer) = other
            .frames_until_corr(unknown, within)
            .await
            .expect("the unknown operation is answered");
        assert_eq!((answer.ty, answer.channel), (TY_ERROR, 0));
        if answer.error_code() == "server_busy" {
            break;
        }
        assert_eq!(answer.error_code(), "unsupported_operation");
        assert!(
            tokio::time::Instant::now() < deadline,
            "the still client never held every pending permit"
        );
    }
    let stop = other
        .control(&serde_json::json!({"op": "host.shutdown"}))
        .await
        .expect("send shutdown");
    let (_, answer) = other
        .frames_until_corr(stop, within)
        .await
        .expect("the stop is answered");
    assert_eq!(answer.json(), serde_json::json!({"op": "host.shutdown"}));
    assert_eq!(answer.ty, TY_RESPONSE);
    assert_eq!(control_response_violation(&answer), None);
    let ended = host.ended().await;
    assert!(ended.is_ok(), "the host ends in {ended:?}");
}

/// Stops that wait on another connection's attempt count under their own connection's bound of 32, which its
/// no-dispatch rejections share: behind 32 of them a request to no route closes the connection, and so does another
/// stop, and behind 31 the request is answered `unknown_channel`, on two connections side by side. Each of their stops
/// is answered with success once the attempt they wait on commits. Stops admitted under the general permits leave room
/// behind the 32, one bound for all connections leaves none for the second 31, and a bound of another size answers or
/// closes at another count.
#[tokio::test]
async fn a_33rd_unsettled_stop_or_rejection_closes_its_connection() {
    let within = Duration::from_secs(30);
    // Dropped to let the first stop's answer commit, and by a failed assertion too, which leaves no thread in the hook.
    let (release, released) = std::sync::mpsc::channel::<()>();
    let released = Mutex::new(released);
    let attempt = Arc::new(tokio::sync::Notify::new());
    let hook: host_runtime::ring_transport::PublishHook = {
        let attempt = Arc::clone(&attempt);
        // Holds the first stop's answer between its publication and its commit.
        Arc::new(move |ty, channel, _, _| {
            if ty as u8 == TY_RESPONSE && channel == 0 {
                attempt.notify_one();
                let _ = released.lock().unwrap().recv();
            }
        })
    };
    let host = TestHost::try_start_with_publish_hook(
        support::TestHandler::new(),
        |config| {
            config.timing.frame_deadline = within;
            config.timing.shutdown_deadline = Duration::from_secs(10);
        },
        Some(hook),
    )
    .await
    .expect("host must publish");
    let shutdown = serde_json::json!({"op": "host.shutdown"});
    let mut owner = host.client().await;
    owner.control(&shutdown).await.expect("send the first stop");
    tokio::time::timeout(within, attempt.notified())
        .await
        .expect("the first stop owns the attempt");

    let mut waiting = Vec::new();
    for (stops, then_a_stop) in [(32, false), (32, true), (31, false), (31, false)] {
        let mut client = host.client().await;
        for _ in 0..stops {
            client.control(&shutdown).await.expect("send a stop");
        }
        if then_a_stop {
            client.control(&shutdown).await.expect("send a stop");
        } else {
            let corr = client.next_corr();
            client
                .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 9, 1, corr, b"{}")
                .await
                .expect("send a request to no route");
        }
        let answer = client.frame_within(within).await;
        let answer = answer.map(|frame| {
            let address = (frame.ty, frame.channel, frame.epoch, frame.corr);
            (address, frame.error_code())
        });
        if stops == 31 {
            let refused = ((TY_ERROR, 9, 1, 32), "unknown_channel".to_owned());
            assert_eq!(answer, Ok(refused));
            waiting.push(client);
        } else {
            assert!(
                matches!(&answer, Err(error) if !error.starts_with("timed out")),
                "the 33rd closes the connection, a stop ({then_a_stop}) or a rejection: {answer:?}"
            );
        }
    }
    drop(release);
    for mut client in waiting {
        let mut settled = HashSet::new();
        while settled.len() < 31 {
            let frame = client
                .frame_within(within)
                .await
                .expect("a waiting stop settles");
            assert_eq!((frame.ty, frame.json()), (TY_RESPONSE, shutdown.clone()));
            assert_eq!(control_response_violation(&frame), None);
            assert!(settled.insert(frame.corr), "one answer for each stop");
        }
        assert_eq!(settled, (1..=31).collect());
        let rest = client.drain_until_close(within).await;
        let rest: Vec<_> = rest.iter().map(|frame| (frame.ty, frame.corr)).collect();
        assert_eq!(rest, [(TY_GOODBYE, 0)], "no stop is answered twice");
    }
    let ended = host.ended().await;
    assert!(ended.is_ok(), "the host ends in {ended:?}");
}

/// Sends a request to a route that never was, which is refused, and returns its correlation.
async fn send_unrouted(client: &mut RawClient) -> u64 {
    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 900, 1, corr, b"{}")
        .await
        .expect("send a request to no route");
    corr
}

/// Leaves `client` with nothing more that its writer can publish: an answer it does not read stands in its ring ahead of
/// the next answer, and published refusals, which `refused` counts, take the ring's other places.
async fn leave_no_room(host: &TestHost, client: &mut RawClient, refused: &AtomicUsize) {
    leave_an_answer_unread(host, client).await;
    let places = host_runtime::ring_transport::ring_profile()
        .geometry()
        .descriptor_depth() as usize
        - 1;
    let before = refused.load(Ordering::SeqCst);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    // One at a time, since each holds a place under the bound until it is published.
    for taken in 1..=places {
        send_unrouted(client).await;
        while refused.load(Ordering::SeqCst) < before + taken {
            assert!(
                tokio::time::Instant::now() < deadline,
                "refusal {taken} is published"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }
}

/// Sends a stop and 31 requests that are refused, one of them for its length, and returns their correlations, the stop's
/// first.
async fn send_a_stop_and_31_refused(client: &mut RawClient) -> Vec<u64> {
    let stop = client
        .control(&serde_json::json!({"op": "host.shutdown"}))
        .await
        .expect("send a stop");
    let over_the_cap = vec![b' '; host_runtime::wire::MAX_CONTROL_BODY_LEN as usize + 1];
    let oversize = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, oversize, &over_the_cap)
        .await
        .expect("send a control request over the cap");
    let mut sent = vec![stop, oversize];
    while sent.len() < 32 {
        sent.push(send_unrouted(client).await);
    }
    sent
}

/// Reads `client` to its close, which comes ahead of any answer to `unsettled`.
async fn assert_closed_ahead_of(client: &mut RawClient, unsettled: &[u64]) {
    let closed = loop {
        match client.frame_within(Duration::from_secs(30)).await {
            Ok(frame) => assert!(!unsettled.contains(&frame.corr), "answered: {frame:?}"),
            Err(error) => break error,
        }
    };
    assert!(!closed.starts_with("timed out"), "{closed}");
}

/// A refusal, and a stop's answer, count under their connection's bound of 32 until they are published: with a stop and
/// 31 refusals unpublished the next request of either kind closes the connection, whether the stop owns the attempt or
/// waits on another's, and all 32 settle once the client reads. A permit that ends as its frame is queued leaves room for
/// the 33rd and fails here.
#[tokio::test]
async fn a_stop_and_31_unpublished_rejections_fill_their_connections_bound() {
    let within = Duration::from_secs(30);
    let (release, released) = std::sync::mpsc::channel::<()>();
    let released = Mutex::new(released);
    let attempt = Arc::new(tokio::sync::Notify::new());
    let refused = Arc::new(AtomicUsize::new(0));
    let held = Arc::new(AtomicBool::new(false));
    let hook: host_runtime::ring_transport::PublishHook = {
        let (attempt, refused, held) = (
            Arc::clone(&attempt),
            Arc::clone(&refused),
            Arc::clone(&held),
        );
        // Counts the refusals, and holds one control answer, once `held` is set, between its publication and its commit.
        Arc::new(move |ty, channel, _, _| {
            if ty as u8 == TY_ERROR {
                refused.fetch_add(1, Ordering::SeqCst);
            } else if channel == 0 && held.swap(false, Ordering::SeqCst) {
                attempt.notify_one();
                let _ = released.lock().unwrap().recv();
            }
        })
    };
    let host = TestHost::try_start_with_publish_hook(
        support::TestHandler::new(),
        |config| {
            config.timing.frame_deadline = within;
            config.timing.shutdown_deadline = Duration::from_secs(10);
        },
        Some(hook),
    )
    .await
    .expect("host must publish");
    let shutdown = serde_json::json!({"op": "host.shutdown"});

    let mut client = host.client().await;
    leave_no_room(&host, &mut client, &refused).await;
    let mut sent = send_a_stop_and_31_refused(&mut client).await;
    sent.push(send_unrouted(&mut client).await);
    assert_closed_ahead_of(&mut client, &sent).await;

    // The close gave the attempt back, and this stop owns it for the rest.
    let mut owner = host.client().await;
    held.store(true, Ordering::SeqCst);
    owner
        .control(&shutdown)
        .await
        .expect("send the owner's stop");
    tokio::time::timeout(within, attempt.notified())
        .await
        .expect("the owner's stop is published");

    let mut client = host.client().await;
    leave_no_room(&host, &mut client, &refused).await;
    let mut sent = send_a_stop_and_31_refused(&mut client).await;
    sent.push(client.control(&shutdown).await.expect("send a stop"));
    assert_closed_ahead_of(&mut client, &sent).await;

    let mut client = host.client().await;
    leave_no_room(&host, &mut client, &refused).await;
    let sent = send_a_stop_and_31_refused(&mut client).await;
    let stop = sent[0];
    let mut unsettled: HashSet<u64> = sent[1..].iter().copied().collect();
    let mut answers = 0;
    while !unsettled.is_empty() || answers < 3 {
        let frame = client.frame_within(within).await.expect("a frame");
        assert_ne!(frame.corr, stop, "the stop waits on the owner's");
        answers += usize::from(frame.ty == TY_RESPONSE);
        if sent.contains(&frame.corr) {
            let expected = if frame.corr == sent[1] {
                (TY_ERROR, 0, "invalid_control_request".to_owned())
            } else {
                (TY_ERROR, 900, "unknown_channel".to_owned())
            };
            assert_eq!((frame.ty, frame.channel, frame.error_code()), expected);
            assert!(unsettled.remove(&frame.corr), "one answer for each");
        }
    }
    drop(release);
    let rest = client.drain_until_close(within).await;
    let rest: Vec<_> = rest.iter().map(|frame| (frame.ty, frame.corr)).collect();
    assert_eq!(rest, [(TY_RESPONSE, stop), (TY_GOODBYE, 0)]);
    let ended = host.ended().await;
    assert!(ended.is_ok(), "the host ends in {ended:?}");
}

/// A client that reads its refusals keeps its connection through more of them than the bound: each gives its place back as
/// it is published. A place that is never given back closes the connection here.
#[tokio::test]
async fn a_client_that_reads_its_refusals_keeps_its_connection_past_the_bound() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    for _ in 0..4 {
        let mut asked = HashSet::new();
        while asked.len() < 32 {
            asked.insert(send_unrouted(&mut client).await);
        }
        while !asked.is_empty() {
            let frame = client.frame_within(Duration::from_secs(30)).await;
            let frame = frame.expect("a refusal");
            assert_eq!(frame.error_code(), "unknown_channel");
            assert!(asked.remove(&frame.corr), "one refusal for each");
        }
    }
    host.shutdown().await.expect("the host stops");
}

const STALL_CHILD_ENV: &str = "EIDNARA_HOST_STALL_LINE_CHILD";
const STALL_CHILD_CORRUPT: &str = "the stall line's child saw its corrupt close";
const STALL_CHILD_END: &str = "the stall line's child is done";
const STALL_LINE: &str = "eidnara-host: closed a connection that left answers unread past the stall bound while another \
                          answer or the host's stop waited";

/// The host reports a retirement under the stall rule in one fixed line on its standard error, and another corrupt close
/// in none: a second run of this binary makes one of each. A host that writes nothing, or a line for every corrupt
/// close, fails here.
#[test]
fn a_stall_retirement_writes_one_line_and_another_corrupt_close_writes_none() {
    use std::io::BufRead as _;
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "stall_line_child", "--ignored", "--nocapture"])
        .env(STALL_CHILD_ENV, "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the child starts");
    // The child ends itself at its own bound, which ends this read, and stays until its last report is read here.
    let mut lines = Vec::new();
    for line in std::io::BufReader::new(child.stderr.take().unwrap()).lines() {
        let line = line.expect("the child's standard error reads to its last report");
        let line = (line.split_once("Z ")).map_or(line.clone(), |(_, text)| text.to_owned());
        lines.push(line);
        if lines.last().is_some_and(|line| line == STALL_CHILD_END) {
            break;
        }
    }
    drop(child.stdin.take());
    let status = child.wait().expect("the child ends");
    assert!(status.success(), "the child failed: {lines:#?}");
    // The host's queue keeps the child's own marks in order with its reports.
    let reports = lines
        .iter()
        .filter(|line| line.starts_with("eidnara-host") || line.starts_with("the stall line's"));
    assert_eq!(
        reports.collect::<Vec<_>>(),
        [STALL_CHILD_CORRUPT, STALL_LINE, STALL_CHILD_END]
    );
}

#[tokio::test]
#[ignore = "a child role that its parent test starts"]
async fn stall_line_child() {
    if std::env::var_os(STALL_CHILD_ENV).is_none() {
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(90));
        std::process::exit(1);
    });
    let within = Duration::from_secs(30);
    let host = TestHost::start_with(|config| {
        config.timing.frame_deadline = within;
        config.timing.shutdown_deadline = Duration::from_secs(10);
        config.timing.stall_bound = Duration::from_millis(300);
    })
    .await;
    // A frame that no client may send is the other corrupt close.
    let mut corrupt = host.client().await;
    corrupt
        .send_frame(TY_RESPONSE, FLAGS_INTERACTIVE, 0, 0, 1, b"{}")
        .await
        .expect("send a frame of the host's own kind");
    let closed = corrupt.frame_within(within).await;
    assert!(
        matches!(&closed, Err(error) if !error.starts_with("timed out")),
        "{closed:?}"
    );
    host_runtime::reportln!("{STALL_CHILD_CORRUPT}");

    let mut other = host.client().await;
    let beside = open(&mut other, "beside").await;
    let mut still = host.client().await;
    let _late = leave_an_answer_unread(&host, &mut still).await;
    let corr = send_echo(&mut other, beside).await;
    let (_, answer) = other
        .frames_until_corr(corr, within)
        .await
        .expect("the other client is answered behind the retirement");
    assert_eq!(answer.ty, TY_RESPONSE);
    host.shutdown().await.expect("the host stops");
    host_runtime::reportln!("{STALL_CHILD_END}");
    let _ = std::io::stdin().read_line(&mut String::new());
}

#[tokio::test]
async fn closing_a_route_settles_its_admitted_work() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "close")
        .await
        .expect("route");

    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "hang"})),
        )
        .await
        .expect("send");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() == 0 {
        assert!(tokio::time::Instant::now() < deadline, "handler never ran");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
        .await
        .expect("route goodbye");

    // The in-flight request settles as cancelled while the writer is still live.
    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("terminal for the closed route's work");
    assert_eq!(frame.error_code(), "cancelled");

    // The route cleanup callback runs exactly once.
    await_route_gone_once(&host, channel).await;

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn concurrent_requests_never_interleave_frame_bytes() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "concurrent")
        .await
        .expect("route");

    // Overlapping streams and unary work contend for the single writer.
    let mut expected = HashSet::new();
    for _ in 0..6 {
        let corr = client.next_corr();
        expected.insert(corr);
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &mode_body(serde_json::json!({"mode": "stream", "items": 4})),
            )
            .await
            .expect("send stream");
        let corr = client.next_corr();
        expected.insert(corr);
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &support::echo_body("unary"),
            )
            .await
            .expect("send unary");
    }

    // A clean frame decode requires non-interleaved socket writes.
    // No two frames' bytes interleave on the socket.
    let mut settled = HashSet::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    while settled.len() < expected.len() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "settled {settled:?} of {expected:?}"
        );
        let frame: RawFrame = client.frame_within(BUDGET).await.expect("frame");
        assert!(
            frame.ty <= TY_GOODBYE,
            "a torn frame would decode a bogus type"
        );
        assert!(
            expected.contains(&frame.corr),
            "unexpected correlation {}",
            frame.corr
        );
        match frame.ty {
            TY_STREAM_DATA => {}
            TY_RESPONSE | TY_STREAM_END => {
                assert!(settled.insert(frame.corr), "duplicate terminal");
            }
            other => panic!("unexpected frame type {other}"),
        }
    }

    host.shutdown_gracefully().await;
}

fn model_execution_reservation() -> ResourceDeclaration {
    ResourceDeclaration {
        reserved_handler_tasks: 96,
        reserved_pending_requests: 96,
        retained_resident_bytes: 0,
        general_task_hold_bound: 0,
        route_class: RouteClass::Reserved,
    }
}

/// The next reserved-class request is rejected while a general request dispatches.
#[tokio::test]
async fn saturated_model_execution_reserve_cannot_consume_a_general_slot() {
    let (context, local_embeddings, model_execution) = support::stub_trio();
    let model_execution = model_execution.with_resources(model_execution_reservation());
    let composite =
        StaticComposite::new(context.clone(), local_embeddings, model_execution.clone())
            .expect("distinct ids");
    let host = CompositeTestHost::start(composite, |config| {
        // Each pool has one general slot beside the 96-slot reserve.
        config.limits.max_pending_requests = 97;
        config.limits.max_handler_tasks = 97;
    })
    .await;
    let mut client = host.client().await;
    let (br_channel, br_epoch) = client
        .route_open_target(
            "management_surface",
            "model_execution",
            ROOT,
            "opencode",
            "s1",
        )
        .await
        .expect("model_execution binds");
    let (context_channel, context_epoch) = client
        .route_open_target("tool_provider", "context", ROOT, "opencode", "s1")
        .await
        .expect("context binds");

    // Hanging handler tasks hold all 96 reserved pending-request and task permits. One
    // connection may hold at most 63 admitted terminal obligations, so the hangs are split
    // across two connections, each keeping credits free for the requests below.
    let mut second = host.client().await;
    let (second_channel, second_epoch) = second
        .route_open_target(
            "management_surface",
            "model_execution",
            ROOT,
            "opencode",
            "s2",
        )
        .await
        .expect("model_execution binds on the second connection");
    for index in 0..96 {
        let (peer, channel, epoch) = if index % 2 == 0 {
            (&mut client, br_channel, br_epoch)
        } else {
            (&mut second, second_channel, second_epoch)
        };
        let corr = peer.next_corr();
        peer.send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "hang"})),
        )
        .await
        .expect("send reserved hang");
    }
    let deadline = tokio::time::Instant::now() + BUDGET;
    while model_execution.dispatch_count() < 96 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "reserved handlers never occupied their permits"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    // Request 97 on the reserved class fails fast without dispatch.
    let rejected = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            br_channel,
            br_epoch,
            rejected,
            &mode_body(serde_json::json!({"mode": "echo"})),
        )
        .await
        .expect("send overflow");
    let (skipped, frame) = client
        .frames_until_corr(rejected, BUDGET)
        .await
        .expect("busy terminal");
    assert!(skipped.is_empty());
    assert_eq!(frame.error_code(), "server_busy");
    assert_eq!(
        model_execution.dispatch_count(),
        96,
        "the rejected reserved request must never dispatch"
    );

    // The general class is untouched: a context request settles.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            context_channel,
            context_epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "echo"})),
        )
        .await
        .expect("send general request");
    let (skipped, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("general terminal");
    assert!(skipped.is_empty());
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(frame.json()["served_by"], "context");

    drop(client);
    drop(second);
    host.shutdown().await.expect("graceful shutdown");
}

/// Exhausting general capacity rejects further general requests while a reserved-class request dispatches.
#[tokio::test]
async fn saturated_general_capacity_cannot_consume_the_model_execution_reserve() {
    let (context, local_embeddings, model_execution) = support::stub_trio();
    let model_execution = model_execution.with_resources(model_execution_reservation());
    let composite =
        StaticComposite::new(context.clone(), local_embeddings, model_execution.clone())
            .expect("distinct ids");
    let host = CompositeTestHost::start(composite, |config| {
        config.limits.max_pending_requests = 97;
        config.limits.max_handler_tasks = 97;
    })
    .await;
    let mut client = host.client().await;
    let (context_channel, context_epoch) = client
        .route_open_target("tool_provider", "context", ROOT, "opencode", "s1")
        .await
        .expect("context binds");
    let (br_channel, br_epoch) = client
        .route_open_target(
            "management_surface",
            "model_execution",
            ROOT,
            "opencode",
            "s1",
        )
        .await
        .expect("model_execution binds");

    let holding = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            context_channel,
            context_epoch,
            holding,
            &mode_body(serde_json::json!({"mode": "hang"})),
        )
        .await
        .expect("send general hang");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while context.dispatch_count() == 0 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the general handler never occupied its permit"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    let rejected = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            context_channel,
            context_epoch,
            rejected,
            &mode_body(serde_json::json!({"mode": "echo"})),
        )
        .await
        .expect("send general overflow");
    let (skipped, frame) = client
        .frames_until_corr(rejected, BUDGET)
        .await
        .expect("busy terminal");
    assert!(skipped.is_empty());
    assert_eq!(frame.error_code(), "server_busy");
    assert_eq!(context.dispatch_count(), 1);

    // The reserved class stays available to ModelExecution.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            br_channel,
            br_epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "echo"})),
        )
        .await
        .expect("send reserved request");
    let (skipped, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("reserved terminal");
    assert!(skipped.is_empty());
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(frame.json()["served_by"], "model_execution");

    host.shutdown().await.expect("graceful shutdown");
}

/// Work offered from a task that outlived its handler is either joined by route close or
/// refused: no closure starts after route-gone has run. The test opens and closes the route
/// 500 times to expose the race window.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn work_offered_while_the_route_drains_is_joined_or_refused() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    for round in 0..500usize {
        let (channel, epoch) = client
            .route_open(
                LINKED_MODULE_ID,
                ROOT,
                "opencode",
                &format!("orphan-{round}"),
            )
            .await
            .expect("route");
        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &mode_body(serde_json::json!({"mode": "blocking_orphan"})),
            )
            .await
            .expect("send");
        let frame = client.frame_within(BUDGET).await.expect("terminal");
        assert_eq!((frame.corr, frame.ty), (corr, TY_RESPONSE));

        // The varying close delay samples different offer/close interleavings.
        let goodbye_at =
            std::time::Instant::now() + Duration::from_nanos((round % 300) as u64 * 200);
        while std::time::Instant::now() < goodbye_at {
            std::hint::spin_loop();
        }
        client
            .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
            .await
            .expect("route goodbye");
        let deadline = tokio::time::Instant::now() + BUDGET;
        while host.handler.blocking_refused() <= round
            || !host
                .handler
                .route_gones()
                .iter()
                .any(|handle| handle.channel == channel && handle.epoch == epoch)
        {
            assert!(
                tokio::time::Instant::now() < deadline,
                "round {round}: the offer was never refused or route-gone never ran"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        assert_eq!(
            host.handler.blocking_started(),
            host.handler.blocking_started_at_route_gone(),
            "round {round}: blocking work started after route-gone ran"
        );
    }
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn detached_blocking_work_observes_route_cancellation() {
    let host = TestHost::start_with(|config| {
        config.timing.route_close_budget = Duration::from_millis(100);
    })
    .await;
    let release = ReleaseOnDrop(&host.handler);
    let (mut client, channel, epoch, _) =
        start_held_blocking_work(&host, "cooperative", "blocking_cooperative", 1).await;
    assert_eq!(client.frame_within(BUDGET).await.unwrap().ty, TY_RESPONSE);
    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
        .await
        .unwrap();
    let stopped = tokio::time::timeout(Duration::from_secs(1), async {
        while host.handler.blocking_charges_released() == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .is_ok();
    drop(release);
    let shutdown = host.shutdown().await;
    assert!(stopped, "detached work never observed route cancellation");
    assert!(
        shutdown.is_ok(),
        "cooperative close must not trip fatal: {shutdown:?}"
    );
}

/// Longer than both close windows of every `route_close_budget` these tests configure (at most
/// 300 ms), with a margin for a loaded scheduler.
const PAST_BOTH_CLOSE_WINDOWS: Duration = Duration::from_secs(1);

/// Waits for route-gone on `channel` and asserts that it fired exactly once.
async fn await_route_gone_once(host: &TestHost, channel: u16) {
    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        let count = host
            .handler
            .route_gones()
            .iter()
            .filter(|handle| handle.channel == channel)
            .count();
        if count > 0 {
            assert_eq!(count, 1, "route-gone must fire once");
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "route-gone missing after the work stopped"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Asserts that route-gone fired exactly once for `channel` over the whole run; called after
/// shutdown has drained every lifecycle task.
fn assert_route_gone_count(handler: &support::TestHandler, channel: u16) {
    assert_eq!(
        handler
            .route_gones()
            .iter()
            .filter(|handle| handle.channel == channel)
            .count(),
        1,
        "route-gone fired once after every lifecycle task drained"
    );
}

/// Asserts that nothing arrives on `client` within `window`, naming whatever did arrive.
async fn assert_silent(client: &mut RawClient, window: Duration, what: &str) {
    if let Ok(read) = tokio::time::timeout(window, client.expect_frame()).await {
        panic!(
            "{what}: a frame or read result arrived while the blocking work was held: {:?}",
            read.map(|frame| (frame.ty, frame.channel, frame.corr))
        );
    }
}

/// The host keeps serving new connections when a closing connection's blocking work
/// outlives twice `route_close_budget`; the held route keeps its slot, and route-gone runs
/// once after the work stops.
#[tokio::test]
async fn a_dropped_connection_with_work_past_the_close_budget_keeps_the_host_serving() {
    let host = TestHost::start_with(|config| {
        config.timing.route_close_budget = Duration::from_millis(50);
        config.limits.max_routes = 2;
        // One connection slot: the successor connects only after the dropped connection's
        // close returned, which takes the deferred close.
        config.limits.max_connections = 1;
    })
    .await;
    let release = ReleaseOnDrop(&host.handler);
    let (client, channel, _epoch, _corr) =
        start_held_blocking_work(&host, "slow-pass", "blocking_hold", 1).await;
    drop(client);
    tokio::time::sleep(PAST_BOTH_CLOSE_WINDOWS).await;
    assert!(
        host.handler.route_gones().is_empty(),
        "route-gone ran while the blocking work was still held"
    );

    let mut successor = host.client().await;
    let (next_channel, next_epoch) = successor
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "slow-pass")
        .await
        .expect("a new connection opens a route while the old route's work is held");
    assert_eq!(
        successor
            .route_open(LINKED_MODULE_ID, ROOT, "opencode", "slow-pass-third")
            .await,
        Err("target_unavailable".to_owned()),
        "the held route keeps its slot, so a third route exceeds max_routes = 2"
    );
    let corr = successor.next_corr();
    successor
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            next_channel,
            next_epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "echo"})),
        )
        .await
        .expect("send");
    let (_, frame) = successor
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("echo terminal");
    assert_eq!(frame.ty, TY_RESPONSE);

    drop(release);
    await_route_gone_once(&host, channel).await;
    assert_eq!(host.handler.blocking_charges_released(), 1);
    successor
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "slow-pass-third")
        .await
        .expect("route-gone released the held route's slot");
    drop(successor);
    let handler = host.handler.clone();
    let shutdown = host.shutdown().await;
    assert_route_gone_count(&handler, channel);
    assert!(
        shutdown.is_ok(),
        "work that outlived the close budget must not make the host fatal: {shutdown:?}"
    );
}

/// A route `Goodbye` whose blocking work outlives twice `route_close_budget` settles the
/// request as cancelled after the work stops; the connection serves its other routes meanwhile.
#[tokio::test]
async fn a_route_goodbye_with_work_past_the_close_budget_keeps_the_connection_serving() {
    let host = TestHost::start_with(|config| {
        config.timing.route_close_budget = Duration::from_millis(50);
    })
    .await;
    let release = ReleaseOnDrop(&host.handler);
    let (mut client, channel, epoch, corr) =
        start_held_blocking_work(&host, "slow-goodbye", "blocking_hold", 1).await;
    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
        .await
        .expect("route goodbye");
    assert_silent(&mut client, PAST_BOTH_CLOSE_WINDOWS, "route goodbye").await;

    let (other_channel, other_epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "slow-goodbye-other")
        .await
        .expect("the connection opens another route while the closed route's work is held");
    let echo = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            other_channel,
            other_epoch,
            echo,
            &mode_body(serde_json::json!({"mode": "echo"})),
        )
        .await
        .expect("send");
    let (_, frame) = client
        .frames_until_corr(echo, BUDGET)
        .await
        .expect("echo terminal");
    assert_eq!(frame.ty, TY_RESPONSE);

    drop(release);
    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("terminal for the closed route's work");
    assert_eq!(frame.error_code(), "cancelled");
    await_route_gone_once(&host, channel).await;
    let handler = host.handler.clone();
    host.shutdown_gracefully().await;
    assert_route_gone_count(&handler, channel);
}

/// A request whose route close is deferred keeps counting against `max_pending_requests` until
/// its work stops and the close settles it.
#[tokio::test]
async fn a_deferred_request_keeps_its_pending_permit_until_its_work_stops() {
    let host = TestHost::start_with(|config| {
        config.timing.route_close_budget = Duration::from_millis(50);
        config.limits.max_pending_requests = 1;
    })
    .await;
    let mut other = host.client().await;
    let (other_channel, other_epoch) = other
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "pending-other")
        .await
        .expect("route");
    let release = ReleaseOnDrop(&host.handler);
    let (mut client, channel, epoch, corr) =
        start_held_blocking_work(&host, "pending-held", "blocking_hold", 1).await;
    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
        .await
        .expect("route goodbye");
    assert_silent(&mut client, PAST_BOTH_CLOSE_WINDOWS, "route goodbye").await;

    let echo = |client: &mut RawClient| {
        let corr = client.next_corr();
        (corr, mode_body(serde_json::json!({"mode": "echo"})))
    };
    let (busy, body) = echo(&mut other);
    other
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            other_channel,
            other_epoch,
            busy,
            &body,
        )
        .await
        .expect("send");
    let (_, frame) = other
        .frames_until_corr(busy, BUDGET)
        .await
        .expect("busy terminal");
    assert_eq!(frame.error_code(), "server_busy");
    assert_eq!(
        frame.json()["message"],
        "pending request capacity exhausted",
        "the deferred request still holds the only pending permit"
    );
    assert_eq!(
        other
            .route_open(LINKED_MODULE_ID, ROOT, "opencode", "pending-busy-open")
            .await,
        Err("server_busy".to_owned()),
        "route.open meets the held pending slot before any route-capacity check"
    );

    drop(release);
    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("terminal for the closed route's work");
    assert_eq!(frame.error_code(), "cancelled");
    await_route_gone_once(&host, channel).await;
    let (served, body) = echo(&mut other);
    other
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            other_channel,
            other_epoch,
            served,
            &body,
        )
        .await
        .expect("send");
    let (_, frame) = other
        .frames_until_corr(served, BUDGET)
        .await
        .expect("echo terminal");
    assert_eq!(
        frame.ty, TY_RESPONSE,
        "the settled close released the permit"
    );
    let handler = host.handler.clone();
    host.shutdown_gracefully().await;
    assert_route_gone_count(&handler, channel);
}

/// Graceful shutdown that starts while a deferred close waits on held work joins it: once the
/// work stops, the `cancelled` terminal precedes connection `Goodbye`, route-gone runs once
/// before handler shutdown, and shutdown returns `Ok`.
#[tokio::test]
async fn graceful_shutdown_joins_a_deferred_close_before_goodbye() {
    shutdown_joins_a_deferred_close(true).await;
}

/// Graceful shutdown that starts while a route `Goodbye` close is still inside its close windows
/// joins the deferred close that close hands off to.
#[tokio::test]
async fn graceful_shutdown_inside_the_close_windows_joins_the_later_deferred_close() {
    shutdown_joins_a_deferred_close(false).await;
}

async fn shutdown_joins_a_deferred_close(after_windows: bool) {
    let host = TestHost::start_with(|config| {
        config.timing.route_close_budget =
            Duration::from_millis(if after_windows { 50 } else { 300 });
        config.timing.shutdown_deadline = Duration::from_secs(10);
    })
    .await;
    let handler = host.handler.clone();
    let release = ReleaseOnDrop(&handler);
    let (mut client, channel, epoch, corr) =
        start_held_blocking_work(&host, "shutdown-deferred", "blocking_hold", 1).await;
    // The observer connects before the route Goodbye, so its handshake stays outside the
    // timed window.
    let mut observer = if after_windows {
        None
    } else {
        Some(host.client().await)
    };
    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
        .await
        .expect("route goodbye");
    let goodbye_sent = tokio::time::Instant::now();
    if after_windows {
        assert_silent(&mut client, PAST_BOTH_CLOSE_WINDOWS, "route goodbye").await;
    } else {
        // The read loop turns the route Closing as it takes the `Goodbye`, so a request on the
        // route answered `unknown_channel` shows the close has begun, inside its first window.
        let probe = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                probe,
                &mode_body(serde_json::json!({"mode": "echo"})),
            )
            .await
            .expect("send");
        let (_, frame) = client
            .frames_until_corr(probe, BUDGET)
            .await
            .expect("probe terminal");
        assert_eq!(frame.error_code(), "unknown_channel");
    }

    let shutdown = tokio::spawn(host.shutdown());
    if let Some(observer) = observer.as_mut() {
        // `route.open` answers `target_unavailable` once shutdown has begun draining; seeing
        // that inside both 300 ms windows proves shutdown started before the close deferred.
        tokio::time::timeout_at(goodbye_sent + Duration::from_millis(600), async {
            loop {
                match observer
                    .route_open(LINKED_MODULE_ID, ROOT, "opencode", "shutdown-observer")
                    .await
                {
                    Err(code) if code == "target_unavailable" => break,
                    Ok(_) => tokio::time::sleep(Duration::from_millis(5)).await,
                    Err(err) => panic!("shutdown observer failed: {err}"),
                }
            }
        })
        .await
        .expect("shutdown must begin draining inside both 300 ms close windows");
        assert!(
            goodbye_sent.elapsed() < Duration::from_millis(600),
            "shutdown must begin draining inside both 300 ms close windows; it began after {:?}",
            goodbye_sent.elapsed()
        );
    }
    assert_silent(&mut client, PAST_BOTH_CLOSE_WINDOWS, "shutdown").await;
    assert!(
        !shutdown.is_finished(),
        "shutdown waits for the deferred close"
    );
    drop(release);

    let frames = client.drain_until_close(BUDGET).await;
    let terminal = frames
        .iter()
        .position(|frame| frame.corr == corr && frame.channel == channel)
        .expect("the deferred close emits the request's terminal");
    assert_eq!(frames[terminal].error_code(), "cancelled");
    let goodbye = frames
        .iter()
        .position(|frame| frame.ty == TY_GOODBYE && frame.channel == 0)
        .expect("connection goodbye");
    assert!(
        terminal < goodbye,
        "the terminal precedes connection Goodbye"
    );
    let result = shutdown.await.expect("shutdown task");
    assert!(result.is_ok(), "graceful shutdown: {result:?}");
    let events = handler.events();
    let gone = events
        .iter()
        .position(
            |event| matches!(event, support::Event::RouteGone(handle) if handle.channel == channel),
        )
        .expect("route-gone ran");
    let shut = events
        .iter()
        .position(|event| matches!(event, support::Event::Shutdown))
        .expect("handler shutdown ran");
    assert!(gone < shut, "route-gone precedes handler shutdown");
    assert_route_gone_count(&handler, channel);
}

#[tokio::test]
async fn held_blocking_work_retains_handler_and_instance_after_fatal_close() {
    let root = tempfile::tempdir().unwrap();
    let host = TestHost::start_with(|config| {
        config.data_dir = Some(root.path().to_path_buf());
        config.timing.route_close_budget = Duration::from_millis(50);
        config.timing.shutdown_deadline = Duration::from_millis(200);
        config.timing.lifecycle_callback_deadline = Duration::from_millis(50);
    })
    .await;
    let handler = host.handler.clone();
    let release = ReleaseOnDrop(&handler);
    let (_client, _channel, _epoch, _corr) =
        start_held_blocking_work(&host, "fatal-owner", "blocking_hold", 1).await;
    let result = host.shutdown().await;
    let shutdown_ran = handler.events().contains(&support::Event::Shutdown);
    let dropped = handler.handler_dropped();
    let successor = TestHost::try_start_with(support::TestHandler::new(), |config| {
        config.data_dir = Some(root.path().to_path_buf());
    })
    .await;
    let excluded = matches!(successor, Err(host_runtime::HostError::Instance(_)));
    if let Ok(successor) = successor {
        successor.shutdown_gracefully().await;
    }
    drop(release);
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !handler.handler_dropped() && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(result.is_err());
    assert!(
        !shutdown_ran && !dropped && excluded,
        "live work lost ownership: shutdown={shutdown_ran}, dropped={dropped}, successor_excluded={excluded}"
    );
    assert!(
        handler.handler_dropped(),
        "released work must finish deferred cleanup"
    );
}

/// The terminal credit ceiling is per connection and independent of the pending-request limit:
/// with 63 requests admitted and unsettled, the 64th is refused before dispatch even though
/// pending slots remain. A settled terminal returns its credit only once the client has
/// consumed the block, after which the next request dispatches again.
#[tokio::test]
async fn terminal_credits_bound_admission_and_return_with_the_settled_block() {
    const CREDITS: usize = host_runtime::config::TERMINAL_CREDITS_PER_CONNECTION;
    let host = TestHost::start_with(|config| {
        config.limits.max_pending_requests = CREDITS + 8;
    })
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "credits")
        .await
        .expect("route");

    let mut holding = Vec::with_capacity(CREDITS);
    for _ in 0..CREDITS {
        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &mode_body(serde_json::json!({"mode": "hang"})),
            )
            .await
            .expect("send holding");
        holding.push(corr);
    }
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() < CREDITS {
        assert!(
            tokio::time::Instant::now() < deadline,
            "only {} of {CREDITS} holding requests dispatched",
            host.handler.dispatch_count()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let rejected = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            rejected,
            &support::echo_body("one too many"),
        )
        .await
        .expect("send overflow");
    let (skipped, frame) = client
        .frames_until_corr(rejected, BUDGET)
        .await
        .expect("busy terminal");
    assert!(skipped.is_empty(), "holding requests must not settle");
    assert_eq!(frame.ty, TY_ERROR);
    assert_eq!(frame.error_code(), "server_busy");
    assert_eq!(
        frame.json()["message"],
        "terminal capacity exhausted",
        "pending slots remain, so only the terminal credit ceiling can refuse this request"
    );
    assert_eq!(
        host.handler.dispatch_count(),
        CREDITS,
        "a credit refusal must prove no handler dispatch"
    );

    // Settling one holding request frees its credit once the client consumes the terminal.
    let released = holding[0];
    client
        .send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, released, &[])
        .await
        .expect("cancel");
    let (skipped, frame) = client
        .frames_until_corr(released, BUDGET)
        .await
        .expect("cancelled terminal");
    assert!(skipped.is_empty());
    assert_eq!(frame.error_code(), "cancelled");

    // The credit follows the block, not the settlement, so it returns once the host's ring
    // reclaims the consumed terminal; admission is retried until that reclamation lands.
    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        let corr = client.next_corr();
        client
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &support::echo_body("after release"),
            )
            .await
            .expect("send after release");
        let (skipped, frame) = client
            .frames_until_corr(corr, BUDGET)
            .await
            .expect("terminal after release");
        assert!(skipped.is_empty());
        if frame.ty == TY_RESPONSE {
            break;
        }
        assert_eq!(frame.error_code(), "server_busy");
        assert_eq!(frame.json()["message"], "terminal capacity exhausted");
        assert!(
            tokio::time::Instant::now() < deadline,
            "the released credit never returned"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(host.handler.dispatch_count(), CREDITS + 1);

    host.shutdown_gracefully().await;
}

/// Keeps the two tests that hold inbound copies apart. The gate belongs to the process and panics at a second hold, and
/// `cargo test` runs both tests in one process. Each takes the turn first, so it frees its hold before the turn.
#[cfg(feature = "test-support")]
static INBOUND_COPY_TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A request body of at most `INLINE_COPY_MAX_BYTES` is copied on its dispatch task and never
/// waits at the blocking-copy gate, while one byte more takes the blocking thread the gate holds.
#[cfg(feature = "test-support")]
#[tokio::test]
async fn a_body_at_the_inline_limit_copies_on_the_dispatch_task_and_one_byte_more_blocks() {
    use host_runtime::inbound_copy_gate::{INLINE_COPY_MAX_BYTES, hold_inbound_copies_of_len};

    fn echo_body_of_len(len: usize) -> Vec<u8> {
        let base = mode_body(serde_json::json!({"mode": "echo", "pad": ""})).len();
        let body = mode_body(serde_json::json!({"mode": "echo", "pad": "p".repeat(len - base)}));
        assert_eq!(body.len(), len);
        body
    }

    let _turn = INBOUND_COPY_TURN.lock().await;
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "inline-limit")
        .await
        .expect("route");

    let inline = echo_body_of_len(INLINE_COPY_MAX_BYTES);
    let hold = hold_inbound_copies_of_len(u32::try_from(inline.len()).unwrap());
    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, channel, epoch, corr, &inline)
        .await
        .expect("send");
    let (_, terminal) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("an inline copy settles while copies of its length are held");
    assert_eq!(terminal.ty, TY_RESPONSE);
    assert_eq!(hold.started(), 0, "the inline copy never reaches the gate");
    drop(hold);

    let blocking = echo_body_of_len(INLINE_COPY_MAX_BYTES + 1);
    let hold = hold_inbound_copies_of_len(u32::try_from(blocking.len()).unwrap());
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &blocking,
        )
        .await
        .expect("send");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while hold.started() < 1 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the copy one byte over the inline limit never reached the gate"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    hold.release();
    let (_, terminal) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("the released copy settles");
    assert_eq!(terminal.ty, TY_RESPONSE);
    drop(hold);
    host.shutdown_gracefully().await;
}

/// The production inbound copy is request-scoped blocking work: while it is held on its
/// blocking thread, `Cancel`, a route close, and shutdown each wait for it, the transport block
/// it reads stays outstanding, and the block returns once the copy completes.
#[cfg(feature = "test-support")]
#[tokio::test]
async fn cancel_route_close_and_shutdown_wait_for_the_held_production_inbound_copy() {
    use host_runtime::client::Client;
    use host_runtime::inbound_copy_gate::hold_inbound_copies_of_len;

    async fn outstanding(observer: &Client) -> u64 {
        observer
            .host_status()
            .await
            .expect("host.status")
            .shared_memory["returns"]["outstanding"]
            .as_u64()
            .expect("outstanding returns")
    }

    let _turn = INBOUND_COPY_TURN.lock().await;
    for interruption in ["cancel", "route_close", "shutdown"] {
        let host = TestHost::start().await;
        let mut client = host.client().await;
        let (channel, epoch) = client
            .route_open(LINKED_MODULE_ID, ROOT, "opencode", interruption)
            .await
            .expect("route");
        let pad = format!("{interruption}-{}", "p".repeat(128 * 1024));
        let body = mode_body(serde_json::json!({"mode": "echo", "pad": pad}));
        let hold = hold_inbound_copies_of_len(u32::try_from(body.len()).unwrap());
        let corr = client.next_corr();
        client
            .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, channel, epoch, corr, &body)
            .await
            .expect("send");
        let deadline = tokio::time::Instant::now() + BUDGET;
        while hold.started() < 1 {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the copy never started"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let observer = Client::connect(host.publication_path())
            .await
            .expect("observer attaches");
        assert_eq!(
            outstanding(&observer).await,
            1,
            "the held copy keeps its block"
        );

        match interruption {
            "cancel" => client
                .send_frame(TY_CANCEL, FLAGS_PURE_HEADER, channel, epoch, corr, &[])
                .await
                .expect("cancel"),
            "route_close" => client
                .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, channel, epoch, 0, &[])
                .await
                .expect("route goodbye"),
            _ => {}
        }
        if interruption == "shutdown" {
            observer.close().await.expect("observer closes");
            let shutdown = host.shutdown();
            tokio::pin!(shutdown);
            assert!(
                tokio::time::timeout(Duration::from_millis(300), &mut shutdown)
                    .await
                    .is_err(),
                "host.shutdown_during_held_inbound_copy: shutdown finished under a held copy"
            );
            hold.release();
            shutdown
                .await
                .expect("shutdown completes once the copy joins");
            continue;
        }
        assert!(
            tokio::time::timeout(Duration::from_millis(300), client.expect_frame())
                .await
                .is_err(),
            "host.cancel_during_barrier_held_copy: {interruption} settled under a held copy"
        );
        assert_eq!(
            outstanding(&observer).await,
            1,
            "the block stays held while the copy reads it"
        );
        hold.release();
        let (_, terminal) = client
            .frames_until_corr(corr, BUDGET)
            .await
            .expect("terminal");
        assert_eq!(terminal.error_code(), "cancelled", "{interruption}");
        let deadline = tokio::time::Instant::now() + BUDGET;
        while outstanding(&observer).await != 0 {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the copied block never returned"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        observer.close().await.expect("observer closes");
        host.shutdown_gracefully().await;
    }
}

#[cfg(target_os = "linux")]
const STANDING_WRITER_CHILD_ENV: &str = "EIDNARA_HOST_PANIC_BEHIND_A_REPORT_CHILD";

#[cfg(target_os = "linux")]
const SETTLED_WITH: &str = "the panicking request settled with ";

/// Standard error is a pipe that nobody reads, the log's writer stands in the write of a report that the pipe
/// cannot hold, and 64 reports fill the writer's queue behind it. A handler callback then panics, and its request
/// still answers `internal_error`: the hook offers its diagnostic to the queue and goes on without a place there.
/// Where the hook writes to standard error itself, it waits for the writer's write on the thread that polls the
/// handler, where it waits for a place in the queue it waits for the reader, and the request has no answer at the
/// child's bound.
#[cfg(target_os = "linux")]
#[test]
fn a_handler_panic_settles_its_request_while_the_log_writer_stands_in_a_write() {
    use std::io::Write as _;
    use std::process::Stdio;

    // A pipe of one page holds no cut report whole, so the writer stands in the report's write.
    let (reports, unread) = std::io::pipe().expect("pipe");
    rustix::pipe::fcntl_setpipe_size(&reports, 4_096).expect("pipe of one page");
    let mut child = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", "handler_panic_behind_a_standing_writer_child"])
        .args(["--ignored", "--nocapture"])
        .env(STANDING_WRITER_CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(unread)
        .spawn()
        .expect("run the child");

    // Once a byte of the report lies in the pipe, the writer stands in its write.
    let deadline = std::time::Instant::now() + 4 * BUDGET;
    let mut held = false;
    while !held && std::time::Instant::now() < deadline && matches!(child.try_wait(), Ok(None)) {
        std::thread::sleep(Duration::from_millis(1));
        held = rustix::io::ioctl_fionread(&reports).expect("the pipe's bytes") > 0;
    }
    let mut input = child.stdin.take().expect("the child's input");
    let _ = input.write_all(b"\n");
    // The child ends by itself, with its answer or at its own bound.
    let output = child.wait_with_output().expect("the child ends");
    let said = String::from_utf8_lossy(&output.stdout);
    let settled = said.lines().find_map(|line| line.split_once(SETTLED_WITH));

    assert!(held, "the writer wrote nothing of the report");
    assert_eq!(
        settled.map(|(_, code)| code),
        Some("internal_error"),
        "{said}"
    );
}

#[cfg(target_os = "linux")]
#[tokio::test]
#[ignore = "a child role that its parent test starts"]
async fn handler_panic_behind_a_standing_writer_child() {
    use std::io::Read as _;

    if std::env::var_os(STANDING_WRITER_CHILD_ENV).is_none() {
        return;
    }
    // The child's own bound: a hook that waits for the writer holds the one thread of this runtime, and the
    // timeout of the read below with it.
    std::thread::spawn(|| {
        std::thread::sleep(2 * BUDGET);
        println!("{SETTLED_WITH}no answer");
        std::process::exit(1);
    });
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "panic-behind-a-report")
        .await
        .expect("route");
    // 1 MiB is cut to 64 KiB, which the pipe does not hold.
    host_runtime::reportln!("{}", "r".repeat(1024 * 1024));
    // The parent writes one byte once a part of the report lies in the pipe.
    std::io::stdin()
        .read_exact(&mut [0])
        .expect("the parent's byte");
    // The writer holds the long report, so these 64 fill its queue: the hook's line finds no place, and a hook
    // that waits for one holds the thread that polls the handler.
    for _ in 0..64 {
        host_runtime::reportln!("a report that waits");
    }
    let corr = client.next_corr();
    let sent = client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "panic"})),
        )
        .await;
    // No assertion here: a panic's message goes to the standard error that the writer holds.
    let code = match (sent, client.frame_within(BUDGET).await) {
        (Ok(()), Ok(frame)) if frame.ty == TY_ERROR && frame.corr == corr => frame.error_code(),
        (Ok(()), Ok(frame)) => format!("a frame of type {}", frame.ty),
        (sent, frame) => format!("{:?} {:?}", sent.err(), frame.err()),
    };
    println!("{SETTLED_WITH}{code}");
    // The writer still stands in its write, so the process ends here and not behind the host's shutdown. An exit
    // runs no destructor, and the host's data root is a temporary directory.
    drop(host);
    std::process::exit(0);
}
