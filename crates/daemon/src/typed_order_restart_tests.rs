//! The orders of seat h165's table that cross a start of the daemon, for the prototype alone: the store keeps the
//! time a harness gave a queued message in memory, so a start of the daemon leaves it the queue's own time. Run
//! with `cargo test -p daemon --lib typed_order_across_a_start -- --nocapture --test-threads=1`.

use super::typed_order::{HALF_MINUTE, ONE, Rig, TWO, past_the_first_wait, rig, spaces, tabs};
use super::*;

/// What a start of the daemon leaves of the queue: its rows. The handler has forgotten its leases, as the tree's
/// own tests of a start model it, and the store the times that its queued messages came with.
fn start_anew(order: &Rig) {
    start_the_daemon_anew(&order.handler, &order.store);
    order.store.forget_memory_capture_times_for_test();
}

/// The statement of tabs is typed first in every order, so a line with `served=spaces` serves the last typed rule.
#[tokio::test]
async fn typed_order_across_a_start() {
    println!();
    // Tabs is typed first and its turn lasts 40 s, so the queue gets it 28 s behind the statement of spaces,
    // which was typed 10 s later in a turn of 2 s. The queue's clock runs 28 s on between the two.
    for (number, starts, order_words) in [
        (
            "R0",
            false,
            "two sessions inside a minute; queued in the other order, 28 s apart",
        ),
        (
            "R1",
            true,
            "the same; the daemon started anew before the extraction",
        ),
    ] {
        let mut order = rig().await;
        let at = crate::now_ms() - 12_000;
        order.say(spaces(TWO, at + 10_000)).await;
        kernel::test_clock::step(28_000);
        order.say(tabs(ONE, at)).await;
        if starts {
            start_anew(&order);
        }
        order.extract(ONE).await;
        kernel::test_clock::step(-28_000);
        order.report(number, order_words).await;
    }

    for (number, corrects, order_words) in [
        (
            "R2",
            ONE,
            "one session; the first statement's extraction got no answer; the daemon started anew; the correction typed and extracted; then the first",
        ),
        (
            "R3",
            TWO,
            "the same with the correction in a second session",
        ),
    ] {
        let mut order = rig().await;
        order.say(tabs(ONE, crate::now_ms() - HALF_MINUTE)).await;
        order.fail(ONE).await;
        start_anew(&order);
        order.say(spaces(corrects, crate::now_ms())).await;
        order.extract(corrects).await;
        past_the_first_wait().await;
        order.extract(ONE).await;
        order.report(number, order_words).await;
    }
    println!("H165|end");
}
