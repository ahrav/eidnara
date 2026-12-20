mod support;

use std::time::Duration;

use support::process_resources::{await_envelope, serial_blocking_runtime, stabilize};

/// Keeps `count` allocating threads alive at once, independently of the runtime's own priming.
fn threads_at_once(count: usize) {
    if count > 0 {
        std::thread::spawn(move || {
            std::hint::black_box(vec![0u8; 64]);
            threads_at_once(count - 1);
        })
        .join()
        .expect("thread joins");
    }
}

#[test]
fn an_idle_blocking_pool_and_exited_threads_leave_the_envelope_unchanged() {
    serial_blocking_runtime().block_on(async {
        let baseline = stabilize(std::process::id(), Duration::from_secs(10)).await;
        // Past Tokio's default 10 s blocking keep-alive, with no blocking work.
        tokio::time::sleep(Duration::from_secs(11)).await;
        // A crash cycle can hold three short-lived threads at once, plus a failed attempt's.
        threads_at_once(4);
        let context = "after an idle pool and four threads at once";
        await_envelope(
            std::process::id(),
            baseline,
            1 << 20,
            Duration::from_secs(10),
            context,
        )
        .await;
    });
}
