//! Which of two statements the user typed later, by the time that the harness gave each message.
//!
//! The user types a rule in one harness at five past ten, and an older sentence on the same port, typed in the other
//! harness at ten, is handed in behind it. Each test plays the model, whose answer names the stored statement under
//! `replaces`. The daemon's clock stands past both times when a message is handed in, but for the times that a case sets
//! ahead of it. It runs on with the host's between the test's steps.

use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use super::*;

/// A daemon with a Pi session and an OpenCode session, and ten o'clock.
struct Morning {
    daemon: KernelDaemon,
    opencode: (RouteHandle, &'static str),
    ten: i64,
}

impl Morning {
    /// Starts the daemon a minute ahead of ten, whose clock then stands at half past. The daemon reads no message that
    /// was typed ahead of the last change of the user's file, which the test wrote just now.
    async fn start() -> Self {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        // The start of a second, so that a case knows which of its times share one.
        let ten = (now.as_secs() + 60) * 1_000;
        kernel::test_clock::step(31 * MINUTE_MS);
        Self {
            daemon,
            opencode,
            ten: ten.try_into().unwrap(),
        }
    }

    /// Ends the daemon, and sets the clock back for the next one of the test, which moved it by `step` meanwhile.
    async fn end(self, step: i64) {
        self.daemon.shutdown().await;
        kernel::test_clock::step(-31 * MINUTE_MS - step);
    }

    /// Hands in one message of the user with the time its harness gives it, in milliseconds behind ten.
    async fn offer(
        &self,
        route: (RouteHandle, &str),
        (id, text): (&str, &str),
        behind_ten: Option<i64>,
    ) {
        let typed_at_ms = behind_ten.map(|behind_ten| self.ten + behind_ten);
        offer_at(&self.daemon, route, (id, "user", text), typed_at_ms).await;
    }

    /// Hands in the rule on `route` with the time `behind_ten` and stores it.
    async fn store_the_rule(&self, route: (RouteHandle, &str), behind_ten: Option<i64>) {
        self.offer(route, ("typed-1", CORRECTION), behind_ten).await;
        extract_on(&self.daemon, route, no_links).await;
    }
}

/// The rule was typed at five past ten and the older sentence at ten, and the sentence is handed in behind the rule and
/// read last. The rule stands alone in the next session's block, and the sentence is kept for search as typed before
/// it. In the second case the daemon's queue is resumed between the two, as a start does, so the rule's time comes out
/// of the rule's record.
///
/// It rejects a daemon that goes by the order of arrival, one that drops the late sentence, and one that holds a rule's
/// time in memory alone.
#[tokio::test]
async fn a_sentence_handed_in_late_replaces_no_rule_that_was_typed_after_it() {
    if ran_in_a_child(
        "typed_time::a_sentence_handed_in_late_replaces_no_rule_that_was_typed_after_it",
    ) {
        return;
    }
    for resumed in [false, true] {
        let morning = Morning::start().await;
        let daemon = &morning.daemon;
        morning
            .store_the_rule(PI_SESSION, Some(5 * MINUTE_MS))
            .await;
        if resumed {
            let store = daemon.memory_store().unwrap();
            store.restart_memory_capture_for_test();
        }
        morning
            .offer(morning.opencode, ("typed-2", FIRST), Some(0))
            .await;
        extract_on(daemon, morning.opencode, replaces).await;
        assert_the_correction_stands(daemon).await;
        assert_drained(daemon, 2).await;
        morning.end(0).await;
    }
}

/// The sentence of ten still waits in OpenCode when the user states the rule in Pi, at five past ten, and is read
/// behind it. The rule stands alone in the next session's block, the sentence is kept for search as typed before it,
/// and the end of the sentence's drain tells its session of no rule, neither as replaced nor as left standing. The
/// same holds where neither message has a time and the order of arrival decides. With the two times the other way
/// round the sentence replaces the rule, and the same answer names the rule as replaced.
///
/// It rejects a daemon that tells a session of a rule that stands as the later statement. The last order shows that
/// the answer read here is the one that tells.
#[tokio::test]
async fn a_sentence_that_waited_beside_a_later_rule_is_kept_for_search_and_its_session_is_told_nothing()
 {
    if ran_in_a_child(
        "typed_time::a_sentence_that_waited_beside_a_later_rule_is_kept_for_search_and_its_session_is_told_nothing",
    ) {
        return;
    }
    for (sentence, rule, is_replaced) in [
        (Some(0), Some(5 * MINUTE_MS), false),
        (None, None, false),
        (Some(5 * MINUTE_MS), Some(0), true),
    ] {
        let morning = Morning::start().await;
        let daemon = &morning.daemon;
        let (route, session) = morning.opencode;
        morning
            .offer(morning.opencode, ("typed-2", FIRST), sentence)
            .await;
        morning.store_the_rule(PI_SESSION, rule).await;
        let (stored, _) = record_of(daemon, CORRECTION).await;
        extract_on(daemon, morning.opencode, replaces_the_rule).await;
        let next = json!({"method": "memory.capture.next", "session_id": session, "model": MODEL});
        let ended = daemon.call_on(route, next).await;
        assert_eq!(ended["state"], "ready", "{ended}");
        let told = ["replaced", "not_replaced"].map(|member| ended.get(member));
        if is_replaced {
            assert_eq!(told, [Some(&json!([stored])), None], "{ended}");
        } else {
            assert_eq!(told, [None, None], "{sentence:?}: {ended}");
            assert_the_correction_stands(daemon).await;
        }
        morning.end(0).await;
    }
}

/// What became of the queue's row of the rule's message ahead of the reading of the sentence.
#[derive(Clone, Copy)]
enum RuleRow {
    Held,
    /// The rule's session is deleted.
    Deleted,
    /// The prune of the rows that are thirty days old took it.
    Pruned,
}

/// The rule `CORRECTION`, stored from one session, and the sentence `FIRST`, read behind it with an answer that
/// replaces it.
struct Telling {
    case: &'static str,
    /// The times of the two that their harnesses give, in milliseconds behind ten.
    rule: Option<i64>,
    sentence: Option<i64>,
    /// Whether the sentence is handed in ahead of the rule, and waits while the rule is stored.
    waits: bool,
    /// Whether the rule is typed in OpenCode, and not in Pi.
    in_opencode: bool,
    /// Whether the sentence is typed in the rule's own session, and not in the other harness.
    in_one_session: bool,
    /// How far the daemon's clock moves between the two hand-ins.
    step: i64,
    row: RuleRow,
    /// Whether a message of the sentence's session is stored ahead of both.
    has_an_earlier_row: bool,
    /// Whether the queue is resumed ahead of the reading of the sentence, as a start of the daemon does.
    resumed: bool,
    /// The one of the two that the next session's block holds.
    stands: &'static str,
}

/// A rule of five past ten, and a sentence of ten that is handed in behind it from another session and replaces it.
const REPLACED: Telling = Telling {
    case: "",
    rule: Some(5 * MINUTE_MS),
    sentence: Some(0),
    waits: false,
    in_opencode: false,
    in_one_session: false,
    step: 0,
    row: RuleRow::Held,
    has_an_earlier_row: false,
    resumed: false,
    stands: FIRST,
};

impl Telling {
    async fn run(self) {
        let morning = Morning::start().await;
        let daemon = &morning.daemon;
        let of_the_rule = match self.in_opencode {
            true => morning.opencode,
            false => PI_SESSION,
        };
        let of_the_sentence = match self.in_opencode == self.in_one_session {
            true => morning.opencode,
            false => PI_SESSION,
        };
        let hand_in = || morning.offer(of_the_sentence, ("typed-2", FIRST), self.sentence);
        if self.has_an_earlier_row {
            let earlier = morning.offer(of_the_sentence, ("typed-0", OTHER), Some(0));
            earlier.await;
            extract_on(daemon, of_the_sentence, no_links).await;
        }
        if self.waits {
            hand_in().await;
            kernel::test_clock::step(self.step);
        }
        morning.store_the_rule(of_the_rule, self.rule).await;
        if !self.waits {
            kernel::test_clock::step(self.step);
            hand_in().await;
        }
        let store = daemon.memory_store().unwrap();
        match self.row {
            RuleRow::Held => {}
            RuleRow::Deleted => {
                let delete = json!({"method": "session.delete", "session_id": of_the_rule.1});
                let deleted = daemon.call_on(of_the_rule.0, delete).await;
                assert_eq!(deleted["ok"], true, "{}: {deleted}", self.case);
            }
            RuleRow::Pruned => {
                let later = morning.ten + 32 * 24 * 60 * MINUTE_MS;
                let pruned = store.prune_terminal_memory_captures(later).unwrap();
                assert_eq!(pruned, 1, "{}", self.case);
            }
        }
        if self.resumed {
            store.restart_memory_capture_for_test();
        }
        extract_on(daemon, of_the_sentence, replaces_the_rule).await;
        self.assert_stands(&morning, of_the_sentence).await;
        morning.end(self.step).await;
    }

    /// Checks the next session's block, that the other statement is kept only where it is the sentence, and that the
    /// queue of the sentence is settled.
    async fn assert_stands(&self, morning: &Morning, (route, session): (RouteHandle, &str)) {
        let (daemon, case) = (&morning.daemon, self.case);
        let (other, kept) = match self.stands == FIRST {
            true => (CORRECTION, 0),
            false => (FIRST, 1),
        };
        let block = next_block(daemon).await;
        assert!(
            block.contains(self.stands) && !block.contains(other),
            "{case}: {block}"
        );
        assert_eq!(stored_of(daemon, other).await, kept, "{case}");
        let next = json!({"method": "memory.capture.next", "session_id": session, "model": MODEL});
        let ended = daemon.call_on(route, next).await;
        assert_eq!(
            (&ended["state"], &ended["failed"]),
            (&json!("ready"), &json!(0)),
            "{case}: {ended}"
        );
    }
}

/// The sentence is the later one by its harness's time, handed in behind the rule or ahead of it, and replaces the
/// rule. In the last case the harness's clock of the rule runs an hour ahead: the rule was typed no later than the
/// daemon got it, at half past ten, and the sentence of twenty to eleven, handed in a quarter of an hour later,
/// corrects it.
///
/// It rejects a daemon that keeps out each sentence of another session, one that goes by the order of arrival alone,
/// and one that takes a time from the future as it is.
#[tokio::test]
async fn a_correction_that_was_typed_later_replaces_its_rule() {
    if ran_in_a_child("typed_time::a_correction_that_was_typed_later_replaces_its_rule") {
        return;
    }
    let cases = [
        Telling {
            case: "handed in behind the rule",
            rule: Some(0),
            sentence: Some(5 * MINUTE_MS),
            ..REPLACED
        },
        Telling {
            case: "handed in ahead of the rule",
            rule: Some(0),
            sentence: Some(5 * MINUTE_MS),
            waits: true,
            ..REPLACED
        },
        Telling {
            case: "behind a rule whose time is ahead of the daemon's clock",
            rule: Some(90 * MINUTE_MS),
            sentence: Some(40 * MINUTE_MS),
            step: 15 * MINUTE_MS,
            ..REPLACED
        },
    ];
    for case in cases {
        case.run().await;
    }
}

/// The daemon's clock is set back ten minutes between the two hand-ins, so the stamps of the two rows stand in the
/// other order than their numbers. The typed times name the one that arrived first as the later one, and the order of
/// arrival decides. It rejects a daemon that compares the typed times alone.
#[tokio::test]
async fn a_clock_that_was_set_back_between_two_statements_leaves_the_order_of_arrival() {
    if ran_in_a_child(
        "typed_time::a_clock_that_was_set_back_between_two_statements_leaves_the_order_of_arrival",
    ) {
        return;
    }
    let set_back = Telling {
        case: "the sentence behind the rule",
        step: -10 * MINUTE_MS,
        ..REPLACED
    };
    set_back.run().await;
    let set_back = Telling {
        case: "the sentence ahead of the rule",
        rule: Some(0),
        sentence: Some(5 * MINUTE_MS),
        waits: true,
        step: -10 * MINUTE_MS,
        stands: CORRECTION,
        ..REPLACED
    };
    set_back.run().await;
}

/// The typed times decide nothing where one of the two is missing, where both fall in one second, where the two are
/// of one session, and where the queue was resumed while the sentence waited. A rule with no time in its record is a
/// rule of an earlier build. The order of arrival then decides, for the one that arrived first and for the one that
/// arrived last. Two times a millisecond apart in two seconds decide.
///
/// It rejects a daemon that reads a missing time as 0, one that compares milliseconds, and one that asks for no
/// session.
#[tokio::test]
async fn without_a_time_that_decides_the_order_of_arrival_does() {
    if ran_in_a_child("typed_time::without_a_time_that_decides_the_order_of_arrival_does") {
        return;
    }
    let cases = [
        Telling {
            case: "no time of the rule",
            rule: None,
            ..REPLACED
        },
        Telling {
            case: "no time of the rule, which arrived last",
            rule: None,
            waits: true,
            stands: CORRECTION,
            ..REPLACED
        },
        Telling {
            case: "no time of the sentence",
            sentence: None,
            ..REPLACED
        },
        Telling {
            case: "no time of the sentence, which arrived first",
            sentence: None,
            waits: true,
            stands: CORRECTION,
            ..REPLACED
        },
        Telling {
            case: "one second",
            rule: Some(999),
            ..REPLACED
        },
        Telling {
            case: "one second, and the sentence arrived first",
            rule: Some(0),
            sentence: Some(999),
            waits: true,
            stands: CORRECTION,
            ..REPLACED
        },
        Telling {
            case: "two seconds, a millisecond apart",
            rule: Some(1_000),
            sentence: Some(999),
            stands: CORRECTION,
            ..REPLACED
        },
        Telling {
            case: "one session",
            in_one_session: true,
            ..REPLACED
        },
        Telling {
            case: "a sentence queued ahead of a start",
            resumed: true,
            ..REPLACED
        },
    ];
    for case in cases {
        case.run().await;
    }
}

/// A rule of twenty to eleven whose row has left the queue, and an older sentence that was handed in ahead of it and
/// is read last.
const GONE: Telling = Telling {
    rule: Some(40 * MINUTE_MS),
    waits: true,
    step: 15 * MINUTE_MS,
    row: RuleRow::Deleted,
    stands: CORRECTION,
    ..REPLACED
};

/// The user corrects a sentence in the second harness and deletes that session, or the prune of old rows takes the
/// correction's row. The sentence, which waited in the first harness, is read behind that. By its own time, or where the
/// queue holds none by its arrival, it is older than the time that the correction's record holds, so the correction
/// stands: in either harness, behind a start of the daemon, which leaves the queue no typed time of the sentence, and
/// where the sentence was handed in behind the correction.
///
/// It rejects a daemon that takes a correction with no row for the older statement, one that asks for the typed time of
/// the sentence there, and one that goes by its arrival where it holds its time.
#[tokio::test]
async fn a_correction_whose_queue_row_is_gone_outlives_the_sentence_that_waited() {
    if ran_in_a_child(
        "typed_time::a_correction_whose_queue_row_is_gone_outlives_the_sentence_that_waited",
    ) {
        return;
    }
    let cases = [
        Telling {
            case: "a correction of Pi",
            ..GONE
        },
        Telling {
            case: "a correction of OpenCode",
            in_opencode: true,
            ..GONE
        },
        Telling {
            case: "behind a start",
            in_opencode: true,
            resumed: true,
            ..GONE
        },
        Telling {
            case: "pruned",
            in_opencode: true,
            row: RuleRow::Pruned,
            ..GONE
        },
        Telling {
            case: "handed in behind the correction",
            rule: Some(5 * MINUTE_MS),
            waits: false,
            ..GONE
        },
    ];
    for case in cases {
        case.run().await;
    }
}

/// The rule's row is gone, and the sentence corrects the rule: it was typed behind the time that the rule's record
/// holds. In the second case the harness's clock of the rule runs an hour ahead, and the rule counts as typed no later
/// than it arrived. In the last the clock was set back between the rule and the sentence, whose time is then
/// earlier than the rule's; another row of the project that arrived ahead of the sentence with a later
/// stamp shows it.
///
/// It rejects a daemon that keeps out each sentence behind a rule with no row, one that takes a rule's time from the
/// future as it is, and one that asks for no other row.
#[tokio::test]
async fn a_rule_whose_queue_row_is_gone_is_corrected_by_a_later_sentence() {
    if ran_in_a_child("typed_time::a_rule_whose_queue_row_is_gone_is_corrected_by_a_later_sentence")
    {
        return;
    }
    let cases = [
        Telling {
            case: "handed in behind the rule",
            sentence: Some(42 * MINUTE_MS),
            step: 15 * MINUTE_MS,
            row: RuleRow::Deleted,
            ..REPLACED
        },
        Telling {
            case: "behind a rule whose time is ahead of the daemon's clock",
            rule: Some(90 * MINUTE_MS),
            sentence: Some(42 * MINUTE_MS),
            step: 15 * MINUTE_MS,
            row: RuleRow::Deleted,
            ..REPLACED
        },
        Telling {
            case: "behind a clock set back ahead of the sentence",
            rule: Some(25 * MINUTE_MS),
            sentence: Some(18 * MINUTE_MS),
            step: -10 * MINUTE_MS,
            row: RuleRow::Deleted,
            has_an_earlier_row: true,
            ..REPLACED
        },
    ];
    for case in cases {
        case.run().await;
    }
}

/// The user states the rule at five past ten and again at twenty past, while a message of OpenCode waits, so the
/// rule's record names the repeat as its newest statement, with the repeat's own time. A sentence of ten past, handed
/// in behind both, is older than the repeat and replaces nothing. In the second case the harness gives the repeat no
/// time: the record holds none for it, and the order of arrival decides for a sentence of ten.
///
/// It rejects a daemon that compares the time of the rule's first statement in either case.
#[tokio::test]
async fn a_rule_stated_again_goes_by_the_time_of_the_repeat() {
    if ran_in_a_child("typed_time::a_rule_stated_again_goes_by_the_time_of_the_repeat") {
        return;
    }
    let [five, ten, twenty] = [5, 10, 20].map(|minutes| minutes * MINUTE_MS);
    for (again, sentence, stands, other) in [
        (Some(twenty), ten, CORRECTION, FIRST),
        (None, 0, FIRST, CORRECTION),
    ] {
        let morning = Morning::start().await;
        let (daemon, opencode) = (&morning.daemon, morning.opencode);
        morning.store_the_rule(PI_SESSION, Some(five)).await;
        morning.offer(opencode, ("typed-0", OTHER), Some(0)).await;
        morning
            .offer(PI_SESSION, ("typed-3", CORRECTION), again)
            .await;
        extract_on(daemon, PI_SESSION, repeats_the_rule).await;
        let (_, record) = record_of(daemon, CORRECTION).await;
        let mut repeat = json!({"session": SESSION, "message": "typed-3"});
        if let Some(again) = again {
            repeat["said_at_ms"] = json!(morning.ten + again);
        }
        assert_eq!(
            (repeat_of(&record), &record["said_at_ms"]),
            (Some(repeat), &json!(morning.ten + five)),
            "{record}"
        );
        extract_on(daemon, opencode, no_links).await;
        morning
            .offer(opencode, ("typed-4", FIRST), Some(sentence))
            .await;
        extract_on(daemon, opencode, replaces_the_rule).await;
        let block = next_block(daemon).await;
        assert!(
            block.contains(stands) && !block.contains(other),
            "{again:?}: {block}"
        );
        morning.end(0).await;
    }
}

/// A sentence of two past ten waits in the other harness while the user's rule is stored and stated again, and the rule
/// outlives it, as by the order of arrival. In the first case the repeat was typed at ten, ahead of the rule, whose
/// record keeps the rule's own later time. In the second the harness gave the rule no time, and the record takes none
/// from the repeat. In the third the sentence was handed in ahead of both and was typed between them, so the record
/// names the repeat, though the rule's row stands behind the sentence already. In the fourth the repeat has no time, as
/// an edit of the rule's own message has none, and the record so holds none. A further repeat of six past ten leaves
/// each record and its row as they are.
///
/// It rejects a daemon that records the time of the repeat as it is, one that records a repeat by the order of
/// arrival alone or by its typed time alone, and one that writes the rule anew at each repeat while a message waits.
#[tokio::test]
async fn a_rule_stated_again_outlives_a_sentence_that_waited_meanwhile() {
    if ran_in_a_child("typed_time::a_rule_stated_again_outlives_a_sentence_that_waited_meanwhile") {
        return;
    }
    let minutes = |minutes: i64| minutes * MINUTE_MS;
    for (case, rule, repeat, is_ahead, recorded) in [
        ("a repeat typed ahead", Some(5), Some(0), false, Some(5)),
        ("a rule with no time", None, Some(0), false, None),
        (
            "a sentence between the two",
            Some(1),
            Some(5),
            true,
            Some(5),
        ),
        ("a repeat with no time", Some(1), None, true, None),
    ] {
        let morning = Morning::start().await;
        let (daemon, opencode) = (&morning.daemon, morning.opencode);
        let hand_in = || morning.offer(opencode, ("typed-2", FIRST), Some(minutes(2)));
        if is_ahead {
            hand_in().await;
        }
        morning.store_the_rule(PI_SESSION, rule.map(minutes)).await;
        if !is_ahead {
            hand_in().await;
        }
        let mut stated_again = json!({"session": SESSION, "message": "typed-3"});
        if let Some(recorded) = recorded {
            stated_again["said_at_ms"] = json!(morning.ten + minutes(recorded));
        }
        let mut rules = Vec::new();
        for (id, typed) in [("typed-3", repeat), ("typed-4", Some(6))] {
            let repeat = (id, CORRECTION);
            morning.offer(PI_SESSION, repeat, typed.map(minutes)).await;
            extract_on(daemon, PI_SESSION, repeats_the_rule).await;
            let (rule, record) = record_of(daemon, CORRECTION).await;
            assert_eq!(
                repeat_of(&record).as_ref(),
                Some(&stated_again),
                "{case}, {id}: {record}"
            );
            rules.push(rule);
        }
        assert_eq!(
            rules[0], rules[1],
            "{case}: a further repeat leaves the row"
        );
        extract_on(daemon, opencode, replaces_the_rule).await;
        assert_the_correction_stands(daemon).await;
        morning.end(0).await;
    }
}

/// The rule was typed at twenty-five past ten, and the daemon's clock is set back ten minutes ahead of its repeat, whose
/// arrival bounds the time that the record keeps. So the sentence of twenty-two past, which the user types behind both
/// by the clock that was set back, corrects the rule. It rejects a daemon that keeps the rule's time as it was.
#[tokio::test]
async fn a_rule_stated_again_is_no_later_than_the_arrival_of_the_repeat() {
    if ran_in_a_child("typed_time::a_rule_stated_again_is_no_later_than_the_arrival_of_the_repeat")
    {
        return;
    }
    let morning = Morning::start().await;
    let (daemon, opencode) = (&morning.daemon, morning.opencode);
    let minutes = |minutes: i64| Some(minutes * MINUTE_MS);
    morning.store_the_rule(PI_SESSION, minutes(25)).await;
    morning
        .offer(opencode, ("typed-0", OTHER), minutes(0))
        .await;
    kernel::test_clock::step(-10 * MINUTE_MS);
    let repeat = ("typed-3", CORRECTION);
    morning.offer(PI_SESSION, repeat, minutes(12)).await;
    extract_on(daemon, PI_SESSION, repeats_the_rule).await;
    let (_, record) = record_of(daemon, CORRECTION).await;
    let store = daemon.memory_store().unwrap();
    let arrival = "SELECT created_at_ms FROM memory_capture_jobs WHERE message_id='typed-3'";
    let arrival = store.with_conn_for_test(|conn| conn.query_row(arrival, [], |row| row.get(0)));
    let arrival: i64 = arrival.unwrap();
    assert_eq!(
        record["stated_again"],
        json!({"session": SESSION, "message": "typed-3", "said_at_ms": arrival}),
        "{record}"
    );
    kernel::test_clock::step(5 * MINUTE_MS);
    extract_on(daemon, opencode, no_links).await;
    morning
        .offer(opencode, ("typed-4", FIRST), minutes(22))
        .await;
    extract_on(daemon, opencode, replaces_the_rule).await;
    let block = next_block(daemon).await;
    assert!(
        block.contains(FIRST) && !block.contains(CORRECTION),
        "{block}"
    );
    morning.end(-5 * MINUTE_MS).await;
}

/// A sentence of two past ten of the other harness, and an edit of the message of the rule. In the first case the rule
/// is of ten, the sentence waits, and it is read ahead of the edit: the time of the first words does not decide beside
/// an edit that arrived behind the sentence, and the rule stands, as by the order of arrival. In the second the rule is
/// of five past ten and the sentence is handed in behind the edit: the times decide, and the rule stands. In the third
/// the edit drops the rule's words and is read ahead of the sentence, so no repeat is recorded: the rule, which no
/// message replaces, stands as by the order of arrival. In the fourth the rule is of ten and the sentence is handed in
/// behind the edit: the times decide, and the sentence replaces the rule, with no rule that it was typed before. In
/// the last the order is the first, and the prune took the first row of the rule's message ahead of the reading: the
/// queue holds one row of that message, so the times decide, and the sentence replaces the rule.
///
/// It rejects a daemon that compares the first words' time with the row of the edit, one that sets the times aside
/// beside every edit, one that asks whether the edit still waits, one that keeps every rule whose message has two
/// rows, wherever the edit arrived, and one that still takes a message for an edited one where the queue holds one row
/// of it.
#[tokio::test]
async fn a_rule_outlives_a_sentence_that_is_read_ahead_of_an_edit_of_its_message() {
    if ran_in_a_child(
        "typed_time::a_rule_outlives_a_sentence_that_is_read_ahead_of_an_edit_of_its_message",
    ) {
        return;
    }
    // `replaced` is set where the sentence replaces the rule, with what became of the first row of the rule's message.
    for (case, rule, edited, is_ahead, is_read, replaced) in [
        ("read ahead of the edit", 0, EDITED, true, false, None),
        ("handed in behind the edit", 5, EDITED, false, false, None),
        (
            "read behind an edit that drops the rule",
            0,
            OTHER,
            true,
            true,
            None,
        ),
        (
            "typed behind the edit",
            0,
            EDITED,
            false,
            false,
            Some(RuleRow::Held),
        ),
        (
            "the first row pruned",
            0,
            EDITED,
            true,
            false,
            Some(RuleRow::Pruned),
        ),
    ] {
        let morning = Morning::start().await;
        let (daemon, opencode) = (&morning.daemon, morning.opencode);
        let hand_in = || morning.offer(opencode, ("typed-2", FIRST), Some(2 * MINUTE_MS));
        let rule = Some(rule * MINUTE_MS);
        morning.store_the_rule(PI_SESSION, rule).await;
        if is_ahead {
            hand_in().await;
        }
        morning.offer(PI_SESSION, ("typed-1", edited), rule).await;
        if !is_ahead {
            hand_in().await;
        }
        if is_read {
            extract_on(daemon, PI_SESSION, no_links).await;
        }
        if let Some(RuleRow::Pruned) = replaced {
            let later = morning.ten + 32 * 24 * 60 * MINUTE_MS;
            let store = daemon.memory_store().unwrap();
            let pruned = store.prune_terminal_memory_captures(later).unwrap();
            assert_eq!(pruned, 1, "{case}");
        }
        extract_on(daemon, opencode, replaces_the_rule).await;
        if replaced.is_some() {
            let block = next_block(daemon).await;
            assert!(
                block.contains(FIRST) && !block.contains(CORRECTION),
                "{case}: {block}"
            );
            let (_, record) = record_of(daemon, FIRST).await;
            assert_eq!(record.get("typed_before"), None, "{case}: {record}");
            morning.end(0).await;
            continue;
        }
        assert_the_correction_stands(daemon).await;
        if !is_read {
            extract_on(daemon, PI_SESSION, repeats_the_rule).await;
        }
        assert_drained(daemon, 3).await;
        assert_eq!(delivered_of(daemon, CORRECTION).await, 1, "{case}");
        assert_eq!(delivered_of(daemon, FIRST).await, 0, "{case}");
        morning.end(0).await;
    }
}

/// A message typed at ten holds other words first. A sentence of five past ten waits in the other harness, and the user
/// edits the message into the rule, which its harness offers under the same id and with the time of the first words. The
/// edit is the user's later word: the rule has no typed time, the order of arrival decides, and the rule stands. It
/// rejects a daemon that takes the time of the first words for that of the edit.
#[tokio::test]
async fn a_message_edited_into_a_rule_goes_by_the_arrival_of_the_edit() {
    if ran_in_a_child("typed_time::a_message_edited_into_a_rule_goes_by_the_arrival_of_the_edit") {
        return;
    }
    let morning = Morning::start().await;
    let (daemon, opencode) = (&morning.daemon, morning.opencode);
    morning.offer(PI_SESSION, ("edited", OTHER), Some(0)).await;
    extract_on(daemon, PI_SESSION, no_links).await;
    let sentence = ("typed-2", FIRST);
    morning.offer(opencode, sentence, Some(5 * MINUTE_MS)).await;
    morning
        .offer(PI_SESSION, ("edited", CORRECTION), Some(0))
        .await;
    extract_on(daemon, PI_SESSION, no_links).await;
    let (_, record) = record_of(daemon, CORRECTION).await;
    assert_eq!(record.get("said_at_ms"), None, "{record}");
    extract_on(daemon, opencode, replaces_the_rule).await;
    assert_the_correction_stands(daemon).await;
    morning.end(0).await;
}

/// Which repeats of a rule are recorded as its newest statement by the typed times. The rule is of one second past ten
/// and its row stands behind the message that waits ahead, where one does, so by the order of arrival no repeat is
/// recorded. One is where a message waits that was typed behind the rule and ahead of the repeat, wherever it stands,
/// while some message waits ahead of the repeat: also for an edit of the rule's own message, which has no time and
/// counts from its arrival. A waiting message of the rule's own time or of the repeat's, or with no time, is not
/// between the two.
///
/// It rejects a daemon that takes either end for a time between, one that asks for the messages ahead alone, and one
/// that gives an edit the time of the first words.
#[tokio::test]
async fn a_repeat_is_recorded_beside_a_message_typed_between_it_and_its_rule() {
    if ran_in_a_child(
        "typed_time::a_repeat_is_recorded_beside_a_message_typed_between_it_and_its_rule",
    ) {
        return;
    }
    const BETWEEN: Option<i64> = Some(1_500);
    let (repeat, edit) = (("typed-3", CORRECTION), ("typed-1", EDITED));
    // The message that waits ahead, the one that waits behind the repeat, the repeat, and what the record names.
    let cases = [
        ("behind alone", None, BETWEEN, repeat, None),
        ("behind", Some(Some(0)), BETWEEN, repeat, Some(Some(1_900))),
        (
            "within a second",
            Some(BETWEEN),
            None,
            repeat,
            Some(Some(1_900)),
        ),
        ("at the rule's time", Some(Some(1_000)), None, repeat, None),
        (
            "at the repeat's time",
            Some(Some(1_900)),
            None,
            repeat,
            None,
        ),
        ("with no time", Some(None), None, repeat, None),
        ("beside an edit", Some(BETWEEN), None, edit, Some(None)),
    ];
    for (case, ahead, behind, (id, text), recorded) in cases {
        let morning = Morning::start().await;
        let (daemon, opencode) = (&morning.daemon, morning.opencode);
        if let Some(ahead) = ahead {
            morning.offer(opencode, ("typed-0", OTHER), ahead).await;
        }
        morning.store_the_rule(PI_SESSION, Some(1_000)).await;
        morning.offer(PI_SESSION, (id, text), Some(1_900)).await;
        if behind.is_some() {
            morning.offer(opencode, ("typed-2", FIRST), behind).await;
        }
        extract_on(daemon, PI_SESSION, repeats_the_rule).await;
        let (_, record) = record_of(daemon, CORRECTION).await;
        let expected = recorded.map(|said| {
            let mut stated_again = json!({"session": SESSION, "message": id});
            if let Some(said) = said {
                stated_again["said_at_ms"] = json!(morning.ten + said);
            }
            stated_again
        });
        assert_eq!(repeat_of(&record), expected, "{case}: {record}");
        morning.end(0).await;
    }
}

/// The time of a message is on the facts of a user's message alone: an assistant's report of a message with a time
/// holds none, nor does the record by which the user's statement is approved.
#[tokio::test]
async fn the_typed_time_stands_on_a_fact_of_the_users_message_alone() {
    if ran_in_a_child("typed_time::the_typed_time_stands_on_a_fact_of_the_users_message_alone") {
        return;
    }
    let morning = Morning::start().await;
    let daemon = &morning.daemon;
    morning.store_the_rule(PI_SESSION, Some(0)).await;
    let report = ("typed-2", "assistant", REPORT);
    offer_at(daemon, PI_SESSION, report, Some(morning.ten + MINUTE_MS)).await;
    extract_on(daemon, PI_SESSION, no_links).await;
    let read = daemon.read("explicit_search", None, None).await;
    let mut timed = Vec::new();
    for row in read["rows"].as_array().unwrap() {
        let domain = row["object"]["domain_id"].as_str().unwrap();
        timed.push((
            domain,
            row.to_string().contains(REPORT),
            row.to_string().contains("said_at_ms"),
        ));
    }
    timed.sort();
    assert_eq!(
        timed,
        [
            ("memory", false, true),
            ("memory", true, false),
            ("user-statements", false, false)
        ],
        "{read}"
    );
    morning.end(0).await;
}

/// The lines of the next session's block that hold one of `words`, each as the time that it gives, in minutes behind ten,
/// and its words.
async fn lines_with<'a>(morning: &Morning, words: &[&'a str]) -> Vec<(Option<i64>, &'a str)> {
    let block = next_block(&morning.daemon).await;
    let of = |line: &str| {
        let text = words.iter().find(|text| line.ends_with(*text))?;
        let time = line.split_once(" [").map(|(_, rest)| {
            let (time, _) = rest.split_once(']').unwrap();
            let time = chrono::NaiveDateTime::parse_from_str(time, "%Y-%m-%dT%H:%MZ").unwrap();
            time.and_utc().timestamp_millis() - morning.ten.div_euclid(MINUTE_MS) * MINUTE_MS
        });
        Some((time.map(|behind_ten| behind_ten / MINUTE_MS), *text))
    };
    block.split("\\n").filter_map(of).collect()
}

/// The model names no rule that the user's correction changes, so both stand. The next session's block has the one that
/// was typed later below the other, with the time of each, also where the earlier one is read last. The user then states
/// the earlier rule again, word for word and with nothing that waits: it is the newer word, and its line stands below with
/// the time of the repeat, whether the model names the stored rule for it or none. A further repeat, and a repeat of a
/// rule that shares no word with one typed behind it, leave each row as it is.
///
/// It rejects a daemon that orders the lines by their ids or by the order of their recording, one that gives the time of
/// the recording, one that records such a repeat nowhere or only where the model names the rule, and one that writes a rule
/// anew at each repeat.
#[tokio::test]
async fn of_two_rules_that_stand_the_one_typed_later_stands_below() {
    if ran_in_a_child("typed_time::of_two_rules_that_stand_the_one_typed_later_stands_below") {
        return;
    }
    fn repeats<const OF: bool>(offered: &Value) -> Value {
        let text = if OF { FIRST } else { OTHER };
        json!({"content": text, "quote": text, "duplicate_of": offered_id(offered, text)})
    }
    let minutes = |minutes: i64| Some(minutes * MINUTE_MS);
    for (is_read_last, names_it) in [(false, true), (true, true), (true, false)] {
        let morning = Morning::start().await;
        let (daemon, opencode) = (&morning.daemon, morning.opencode);
        let first = (PI_SESSION, ("typed-1", FIRST), 2);
        let correction = (opencode, ("typed-2", CORRECTION), 5);
        morning
            .offer(PI_SESSION, ("typed-0", OTHER), minutes(0))
            .await;
        extract_on(daemon, PI_SESSION, no_links).await;
        let order = match is_read_last {
            false => [first, correction],
            true => [correction, first],
        };
        for (route, message, at) in order {
            morning.offer(route, message, minutes(at)).await;
            extract_on(daemon, route, no_links).await;
        }
        let words = [OTHER, FIRST, CORRECTION];
        let stood = [(Some(0), OTHER), (Some(2), FIRST), (Some(5), CORRECTION)];
        assert_eq!(lines_with(&morning, &words).await, stood, "{is_read_last}");

        let mut rows = Vec::new();
        for (id, at) in [("typed-3", 10), ("typed-4", 15)] {
            morning.offer(PI_SESSION, (id, FIRST), minutes(at)).await;
            let answer = if names_it { repeats::<true> } else { no_links };
            extract_on(daemon, PI_SESSION, answer).await;
            rows.push(record_of(daemon, FIRST).await);
        }
        assert_eq!(rows[0], rows[1], "a further repeat leaves the row");
        let (_, record) = &rows[0];
        let repeat = json!({"session": SESSION, "message": "typed-3", "said_at_ms": morning.ten + 10 * MINUTE_MS});
        assert_eq!(record["stated_again"], repeat, "{record}");
        let other = record_of(daemon, OTHER).await;
        morning
            .offer(PI_SESSION, ("typed-5", OTHER), minutes(20))
            .await;
        extract_on(daemon, PI_SESSION, repeats::<false>).await;
        assert_eq!(record_of(daemon, OTHER).await, other);
        let stands = [(Some(0), OTHER), (Some(5), CORRECTION), (Some(10), FIRST)];
        assert_eq!(lines_with(&morning, &words).await, stands, "{is_read_last}");
        morning.end(0).await;
    }
}

/// The daemon holds the typed time of a message that waits in memory alone. Where a restart comes ahead of the reading, the
/// rule's record holds when the daemon took the message in, which puts it in its place: the earlier rule, typed and
/// handed in first and read last, stands above the one that was typed behind its arrival, and its line gives that time.
///
/// It rejects a daemon whose record then holds no time, which puts the rule ahead of each one that has one whatever was
/// typed first, and one that gives the time of the reading.
#[tokio::test]
async fn a_rule_whose_typed_time_a_restart_took_stands_by_its_arrival() {
    if ran_in_a_child("typed_time::a_rule_whose_typed_time_a_restart_took_stands_by_its_arrival") {
        return;
    }
    let minutes = |minutes: i64| Some(minutes * MINUTE_MS);
    for is_first_late in [true, false] {
        let morning = Morning::start().await;
        let (daemon, opencode) = (&morning.daemon, morning.opencode);
        // The clock stands at half past ten, and at ten to eleven for the second message.
        let [late, soon] = match is_first_late {
            true => [FIRST, CORRECTION],
            false => [CORRECTION, FIRST],
        };
        if !is_first_late {
            morning
                .offer(opencode, ("typed-2", soon), minutes(25))
                .await;
            extract_on(daemon, opencode, no_links).await;
        }
        morning
            .offer(PI_SESSION, ("typed-1", late), minutes(29))
            .await;
        kernel::test_clock::step(20 * MINUTE_MS);
        if is_first_late {
            morning
                .offer(opencode, ("typed-2", soon), minutes(45))
                .await;
            extract_on(daemon, opencode, no_links).await;
        }
        let store = daemon.memory_store().unwrap();
        store.restart_memory_capture_for_test();
        extract_on(daemon, PI_SESSION, no_links).await;
        let (_, record) = record_of(daemon, late).await;
        assert_eq!(record.get("said_at_ms"), None, "{record}");
        let arrived = record["arrived_at_ms"].as_i64().unwrap() - morning.ten;
        assert!((30..33).contains(&(arrived / MINUTE_MS)), "{record}");
        let lines = lines_with(&morning, &[FIRST, CORRECTION]).await;
        let texts: Vec<_> = lines.iter().map(|(_, text)| *text).collect();
        assert_eq!(texts, [FIRST, CORRECTION]);
        let shown = lines.iter().find(|(_, text)| *text == late).unwrap();
        assert!((30..33).contains(&shown.0.unwrap()), "{lines:?}");
        morning.end(20 * MINUTE_MS).await;
    }
}

/// The message of the rule, edited but for the rule's own words.
const EDITED: &str = "Use port 5000 for the staging server, not 4321.\n\nTidy the notes.";

/// The answer that names the stored rule as the copy of the words.
fn repeats_the_rule(offered: &Value) -> Value {
    json!({"content": CORRECTION, "quote": CORRECTION, "duplicate_of": offered_id(offered, CORRECTION)})
}

/// The answer that names the stored rule as the one replaced.
fn replaces_the_rule(offered: &Value) -> Value {
    json!({"replaces": offered_id(offered, CORRECTION)})
}

/// The request to the model for a sentence and a rule that both have a time: the members that it had before a message
/// had one, the prompt byte for byte, and the instructions by their digest, taken with `sha256sum` of the text that the
/// daemon answered ahead of the change. A change of the instructions on purpose states the digest anew. It rejects a
/// daemon that tells the model of a time or of a session.
#[tokio::test]
async fn the_request_to_the_model_holds_no_time() {
    if ran_in_a_child("typed_time::the_request_to_the_model_holds_no_time") {
        return;
    }
    let morning = Morning::start().await;
    morning
        .store_the_rule(PI_SESSION, Some(5 * MINUTE_MS))
        .await;
    let (route, session) = morning.opencode;
    morning
        .offer(morning.opencode, ("typed-2", FIRST), Some(0))
        .await;
    let next = json!({"method": "memory.capture.next", "session_id": session, "model": MODEL});
    let mut work = morning.daemon.call_on(route, next).await;
    assert!(work["lease"].take().is_string(), "{work}");
    let instructions = work["system"].take();
    let digest = Sha256::digest(instructions.as_str().unwrap());
    assert_eq!(
        format!("{digest:x}"),
        "a3fc145f3f37e8696d2dbf8a50dc858d0f26af6648890c89a7dbba3e82542738"
    );
    let prompt = concat!(
        r#"{"existing_memories":[{"id":"m1","category":"PROJECT_RULES","#,
        r#""content":"User stated: Use port 5000 for the staging server, not 4321.","#,
        r#""can_replace":true,"user_statement":true}],"#,
        r#""messages":[{"id":"source_1","role":"user","text":"Use port 4321 for the staging server."}]}"#
    );
    assert_eq!(
        work,
        json!({"state": "work", "lease": null, "system": null, "prompt": prompt, "model": MODEL,
            "max_output_tokens": 8192, "max_output_bytes": 131_072, "max_duration_ms": 90_000})
    );
    morning.end(0).await;
}
