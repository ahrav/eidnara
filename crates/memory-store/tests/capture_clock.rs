//! The capture queue under a wall clock that moves: the times it stores are the caller's wall-clock readings,
//! and it compares them with a later reading. Each test passes the readings a faulted clock would give; the
//! store takes its clock as an argument, so no test moves a clock.

use memory_store::MemoryStore;
use memory_store::memory_capture::{CaptureEnqueue, CaptureSource, MAX_CAPTURE_ATTEMPTS};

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
/// the queue reads the stamp as over and offers the turn at each of them.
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
/// was put right before the second. The first one's `created_at_ms` is the later of the two; the queue is read
/// in the order of `rowid`, which the store gives in the order of arrival, so it offers them as typed.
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
/// `a_clock_that_was_ahead_at_one_enqueue_drops_no_source` holds for a waiting turn. That one enqueue deletes
/// no replay identity of a turn whose capture had completed either: a delete on that one reading would have the
/// transcript's next offer queue the turn anew, and the turn would be sent to the model a second time.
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

fn offer(store: &MemoryStore, message_id: &str, now_ms: i64) -> CaptureEnqueue {
    store
        .enqueue_memory_capture(source(message_id, "Use tabs in Makefiles."), now_ms)
        .unwrap()
}

/// A completed turn and an abandoned one, both finished at [`NOON`]: each kind ages by a stamp of its own.
fn finished_turns(store: &MemoryStore) -> [(&'static str, String); 2] {
    ["completed", "abandoned"].map(|message_id| {
        let id = queued(store, message_id, "Use tabs in Makefiles.", NOON);
        let row = store.capture_row_for_test("/project", &id);
        if message_id == "completed" {
            store.prepare_memory_capture(row, "[]").unwrap();
            assert!(store.complete_memory_capture(row, 7).unwrap());
        } else {
            for _ in 0..MAX_CAPTURE_ATTEMPTS {
                assert!(store.begin_memory_capture_attempt(row, NOON).unwrap());
                store
                    .fail_memory_capture(row, "extraction_failed", NOON, true, NOON)
                    .unwrap();
            }
        }
        (message_id, id)
    })
}

/// Offers each of `finished` again: a replay of its job, or queued anew under the same id.
fn assert_offered(store: &MemoryStore, finished: &[(&str, String)], now_ms: i64, replayed: bool) {
    for (message_id, id) in finished {
        assert_eq!(
            offer(store, message_id, now_ms),
            CaptureEnqueue::Accepted {
                job_id: id.clone(),
                replayed
            },
            "{message_id} at {now_ms}"
        );
    }
}

/// Half an hour short of their 30 days, by one clock that runs ahead at one enqueue and is then put right: by an
/// hour and by two, the shortest and the longest step at which a prune deletes. Neither turn is 30 days old, so
/// both are replays. They still are an hour on: behind the hour no prune is due there, and behind the two the
/// prune's earlier reading is the clock put right. The control is an hour later again, past the 30 days by both.
#[test]
fn one_reading_ahead_deletes_no_finished_turn_before_its_30_days() {
    for ahead_ms in [HOUR_MS, 2 * HOUR_MS] {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let finished = finished_turns(&store);
        let near = NOON + 30 * DAY_MS - 30 * MINUTE_MS;
        offer(&store, "typed-in-time", near);
        offer(&store, "typed-while-ahead", near + ahead_ms);
        for (since_near_ms, replayed) in [(0, true), (HOUR_MS, true), (2 * HOUR_MS, false)] {
            let now_ms = near + MINUTE_MS + since_near_ms;
            assert_offered(&store, &finished, now_ms, replayed);
        }
    }
}

/// The clock stands 31 days ahead at one enqueue, is set back by an hour while it is still ahead, and is then put
/// right. At the first two readings both finished turns are past their 30 days, so a delete at either would have
/// the next offer queue them anew. The hour back is as long as a step forward at which a prune deletes.
#[test]
fn a_clock_that_was_ahead_and_is_set_back_in_steps_deletes_no_finished_turn() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "capture");
    let finished = finished_turns(&store);
    let ahead = NOON + 31 * DAY_MS;
    offer(&store, "typed-while-ahead", ahead);
    for now_ms in [ahead - HOUR_MS, NOON + 2 * MINUTE_MS] {
        assert_offered(&store, &finished, now_ms, true);
        assert_eq!(ripe(&store, now_ms), ["typed-while-ahead"], "at {now_ms}");
    }
}
