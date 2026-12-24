//! The capture queue under a wall clock that moves: the times it stores are the caller's wall-clock readings,
//! and it compares them with a later reading. Each test passes the readings a faulted clock would give; the
//! store takes its clock as an argument, so no test moves a clock.

use memory_store::MemoryStore;
use memory_store::memory_capture::{CaptureEnqueue, CaptureSource};

/// A wall-clock reading that is right, in milliseconds.
const NOON: i64 = 1_700_000_000_000;
const SECOND_MS: i64 = 1_000;
const MINUTE_MS: i64 = 60 * SECOND_MS;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;
/// The longest wait the daemon writes behind a dispatch: `1_000 << 7` milliseconds
/// (`capture_retry_delay_ms` in `crates/daemon/src/memory_capture.rs`).
const LONGEST_DISPATCH_BACKOFF_MS: i64 = 128 * SECOND_MS;

fn source<'a>(message_id: &'a str, text: &'a str) -> CaptureSource<'a> {
    CaptureSource {
        project: "/project",
        harness: "pi",
        session_id: "session",
        message_id,
        role: "user",
        text,
    }
}

fn queued(store: &MemoryStore, message_id: &str, text: &str, now_ms: i64) -> String {
    match store
        .enqueue_memory_capture(source(message_id, text), now_ms)
        .unwrap()
    {
        CaptureEnqueue::Accepted {
            job_id,
            replayed: false,
        } => job_id,
        other => panic!("{message_id} was not queued anew: {other:?}"),
    }
}

fn ripe(store: &MemoryStore, now_ms: i64) -> Vec<String> {
    store
        .pending_memory_captures("/project", "pi", now_ms)
        .unwrap()
        .into_iter()
        .map(|job| job.message_id)
        .collect()
}

/// The clock reads an hour ahead while a turn is dispatched to the model, the daemon ends inside the
/// dispatch, and the clock is put right before the daemon starts again: what a machine meets whose hardware
/// clock keeps local time, or whose clock a time service corrects after a resume.
///
/// The dispatch wrote `retry_at_ms` an hour and a second ahead of the right time. The turn is asked for at
/// three times behind the restart, each further from that stamp than the longest wait a dispatch stores, so
/// a build that reads such a stamp as over offers the turn at each of them, and so does one that keeps the
/// wait on a clock that does not step.
#[test]
fn a_dispatch_stamped_by_a_clock_that_was_ahead_is_offered_again_once_its_longest_backoff_has_passed()
 {
    let dir = tempfile::tempdir().unwrap();
    let ahead = NOON + HOUR_MS;
    {
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let job = queued(&store, "typed-rule", "Always run the linter first.", ahead);
        let row = store.capture_row_for_test("/project", &job);
        // The daemon's stamp for a first dispatch: its clock's reading and one second.
        assert!(
            store
                .begin_memory_capture_attempt(row, ahead + SECOND_MS)
                .unwrap()
        );
    }
    // The daemon starts again; its clock reads the right time from here on.
    let store = MemoryStore::open_for_test(dir.path(), "capture");
    let mut held_at = Vec::new();
    for waited_ms in [
        LONGEST_DISPATCH_BACKOFF_MS + SECOND_MS,
        10 * MINUTE_MS,
        30 * MINUTE_MS,
    ] {
        if ripe(&store, NOON + waited_ms).is_empty() {
            held_at.push(waited_ms / SECOND_MS);
        }
    }
    assert_eq!(
        held_at,
        Vec::<i64>::new(),
        "seconds after the restart at which the queue still offered nothing of the interrupted turn"
    );
}

/// Two turns of one session wait for extraction. The clock read an hour ahead when the first was queued and
/// was put right before the second. The queue is read in the order of `created_at_ms`, so the turn the user
/// typed second is offered, and sent to the model, ahead of the turn it follows; `rowid`, which the store
/// gives in the order of arrival, would keep them as typed.
#[test]
fn turns_queued_across_a_clock_set_back_are_offered_in_the_order_they_were_typed() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "capture");
    queued(
        &store,
        "first-typed",
        "Deploy from the release branch.",
        NOON + HOUR_MS,
    );
    queued(
        &store,
        "second-typed",
        "Correction: deploy from main, never from the release branch.",
        NOON + MINUTE_MS,
    );
    assert_eq!(
        ripe(&store, NOON + 2 * HOUR_MS),
        ["first-typed", "second-typed"],
        "the turns one drain offers, in its order"
    );
}

/// The clock stands 31 days ahead at one enqueue and is then put right, the fault the store's own test
/// `a_clock_that_was_ahead_at_one_enqueue_drops_no_source` holds for a waiting turn. That one enqueue also
/// deletes the replay identity of every turn whose capture had completed, since the delete of terminal rows
/// runs on one reading of the clock where the expiry of waiting rows asks for two. The transcript's next offer
/// then queues each completed turn anew, and each is sent to the model a second time.
#[test]
fn a_clock_that_was_ahead_at_one_enqueue_sends_no_completed_turn_to_the_model_again() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "capture");
    let completed = queued(&store, "completed", "Use tabs in Makefiles.", NOON);
    let row = store.capture_row_for_test("/project", &completed);
    assert!(
        store
            .begin_memory_capture_attempt(row, NOON + SECOND_MS)
            .unwrap()
    );
    store.prepare_memory_capture(row, "[]").unwrap();
    assert!(store.complete_memory_capture(row, 7).unwrap());

    queued(
        &store,
        "typed-while-ahead",
        "Another turn.",
        NOON + 31 * DAY_MS,
    );

    // The clock is right again, and the harness offers the session's transcript once more.
    assert_eq!(
        store
            .enqueue_memory_capture(
                source("completed", "Use tabs in Makefiles."),
                NOON + 2 * MINUTE_MS
            )
            .unwrap(),
        CaptureEnqueue::Accepted {
            job_id: completed,
            replayed: true
        },
        "the completed turn, offered again two minutes of real time after its capture"
    );
}

/// The clock reads eight days behind when a turn is queued, as a machine with no clock of its own reads after
/// a week switched off, and is put right a minute later. The turn then waits for extraction, as one does
/// whose project has no summarizer chain yet. The first prune behind the step expires nothing: in the daemon
/// that saw the step because the step is longer than two hours, and in a daemon started behind it because a
/// first prune has one reading alone. The next prune, an hour of real time after the turn was typed, reads the
/// turn's age from its stamp and abandons it as one that waited more than seven days: its text is dropped.
#[test]
fn a_turn_queued_by_a_clock_that_was_behind_waits_its_seven_days_once_the_clock_is_right() {
    let mut dropped = Vec::new();
    for restarted_behind_the_step in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut store = MemoryStore::open_for_test(dir.path(), "capture");
        let typed = queued(
            &store,
            "typed-after-a-week-off",
            "Never push to the release branch.",
            NOON - 8 * DAY_MS,
        );
        if restarted_behind_the_step {
            drop(store);
            store = MemoryStore::open_for_test(dir.path(), "capture");
        }
        let typed = store.capture_row_for_test("/project", &typed);
        for (message_id, real_time_since_typed_ms) in [
            ("a-minute-later", MINUTE_MS),
            ("an-hour-later", HOUR_MS + 2 * MINUTE_MS),
        ] {
            queued(
                &store,
                message_id,
                "Another turn.",
                NOON + real_time_since_typed_ms,
            );
            if !store.memory_capture_awaits_extraction(typed).unwrap() {
                dropped.push((
                    restarted_behind_the_step,
                    real_time_since_typed_ms / MINUTE_MS,
                ));
            }
        }
    }
    assert_eq!(
        dropped,
        Vec::<(bool, i64)>::new(),
        "(the daemon was started again behind the step, minutes of real time since the turn was typed) at which \
         the turn waited no longer"
    );
}
