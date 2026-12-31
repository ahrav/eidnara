//! How long a source waits behind a reading of it that ended with no answer of a model, and how long it waits at most.
//!
//! The tests stand in the harness's place and step the wall clock through `kernel::test_clock`, which every clock reading
//! of the capture queue adds, while monotonic time keeps its pace. The step is process-wide, and the summarizer's model
//! is a setting of the user tier alone, so each daemon runs in a child of this test binary with a configuration home of
//! its own.

#![cfg(unix)]

mod support;

use daemon::memory_capture::{STATEMENT_CHANGE_SYSTEM_PROMPT, STATEMENT_READING_SYSTEM_PROMPT};
use host_runtime::{CompositeComponent as _, RouteHandle};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request};

const SECOND_MS: i64 = 1_000;
const MINUTE_MS: i64 = 60 * SECOND_MS;
const HOUR_MS: i64 = 60 * MINUTE_MS;
/// How long a source whose reading is given back waits at most for its extraction.
const BOUND_MS: i64 = 6 * HOUR_MS;
/// The longest wait behind one end.
const LONGEST_WAIT_MS: i64 = 128 * SECOND_MS;

/// The words under which a harness gives a reading back with no answer of a model.
const GIVEN_BACK_AS: [&str; 2] = ["provider_unavailable", "cancelled"];
const FIRST: &str = "We tag quokka releases from the wombat branch.";
const SECOND: &str = "We tag quokka releases from the numbat branch now.";

/// Runs the test `test` in a child whose user tier turns the readings on, and returns what the child's daemon said of a
/// reading. No line of its log holds a word of the messages. `None` in the child itself.
fn said_of_readings(test: &str) -> Option<Vec<String>> {
    const CHILD: &str = "EIDNARA_TEST_READING_WAIT_CHILD";
    if std::env::var_os(CHILD).is_some() {
        return None;
    }
    let tier = json!({
        "history_summarizer": {"model": "test/model"},
        "memory": {"statement_reading": {"enabled": true, "changes": true}},
    });
    let output = support::user_tier_child::run_with_user_tier(test, CHILD, &tier.to_string());
    let log = String::from_utf8(output.stderr).unwrap();
    for word in ["quokka", "wombat", "numbat"] {
        assert!(!log.contains(word), "the log holds {word}:\n{log}");
    }
    let said = log
        .lines()
        .filter_map(|line| line.split_once(" daemon: "))
        .map(|(_, said)| said.to_owned())
        .filter(|said| said.contains("reading"));
    Some(said.collect())
}

/// What the row of a source holds.
#[derive(Debug)]
struct Row {
    retry_at_ms: i64,
    error: Option<String>,
    attempts: i64,
    failures: i64,
    is_complete: bool,
    created_at_ms: i64,
}

struct Rig(KernelDaemon);

/// The wall clock with its step, as the daemon reads it.
fn now_ms() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    i64::try_from(since.unwrap().as_millis()).unwrap() + kernel::wall_clock_step_ms()
}

impl Rig {
    async fn start(data: Option<tempfile::TempDir>) -> Self {
        let options = StartOptions {
            data,
            harness: "pi".to_owned(),
            user_tier: true,
            ..StartOptions::default()
        };
        Self(KernelDaemon::start_with(options).await)
    }

    /// The daemon ends, and another one starts over its store.
    async fn start_again(self) -> Self {
        Self::start(Some(self.0.shutdown_keeping_data().await)).await
    }

    async fn offer(&self, id: &str, text: &str) {
        self.offer_on(7, id, text).await;
    }

    async fn offer_on(&self, channel: u16, id: &str, text: &str) {
        let messages = json!([{"id": id, "role": "user", "text": text}]);
        let offer =
            json!({"method": "memory.capture", "session_id": SESSION, "messages": messages});
        let queued = self.call_on(channel, offer).await;
        assert_eq!(queued["jobs"].as_array().map(Vec::len), Some(1), "{queued}");
    }

    async fn call_on(&self, channel: u16, request: Value) -> Value {
        let route = RouteHandle { channel, epoch: 1 };
        self.0.call_on(route, request).await
    }

    async fn next(&self) -> Value {
        self.next_on(7).await
    }

    async fn next_on(&self, channel: u16) -> Value {
        let next = json!({"method": "memory.capture.next", "session_id": SESSION});
        self.call_on(channel, next).await
    }

    /// The next work, which is of `kind`.
    async fn next_is(&self, kind: &str) -> Value {
        let work = self.next().await;
        assert_eq!(kind_of(&work), kind);
        work
    }

    /// Gives `work` back with no answer of a model, under a word that stands for the `end`th such end.
    async fn give_back(&self, work: &Value, end: usize) {
        self.give_back_on(7, work, end).await;
    }

    async fn give_back_on(&self, channel: u16, work: &Value, end: usize) {
        let ended = json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "error": GIVEN_BACK_AS[end % 2]});
        assert_eq!(self.call_on(channel, ended).await["state"], "pending");
    }

    /// Answers `work` as a model that names the message's first line as a lasting statement, and as a replacement of the
    /// delivered one, and that extracts nothing.
    async fn answer(&self, work: &Value) {
        self.answer_on(7, work).await;
    }

    async fn answer_on(&self, channel: u16, work: &Value) {
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let said = prompt["message"]
            .as_str()
            .and_then(|text| text.lines().next());
        let output = match kind_of(work) {
            "reading" => {
                json!({"statements": [{"quote": said, "holds": "lasting", "speaker": "user"}]})
            }
            "changes" => json!({"changes": [
                {"quote": said, "changes": "s1", "how": "replaces", "speaker": "user", "sure": true}]}),
            _ => {
                json!({"version": 1, "decisions": [{"message_id": "source_1", "memories": []}]})
            }
        };
        let answered = json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": output.to_string()});
        assert_eq!(self.call_on(channel, answered).await["state"], "processed");
    }

    /// Queues a message and answers what the queue asks for it, so its first line is delivered as a statement.
    async fn state(&self, id: &str, text: &str) {
        self.offer(id, text).await;
        for _ in 0..3 {
            let work = self.next().await;
            if work["state"] != "work" {
                break;
            }
            self.answer(&work).await;
        }
        assert!(self.row(id).is_complete);
    }

    fn row(&self, id: &str) -> Row {
        let sql = "SELECT retry_at_ms,last_error,attempts,failures,commit_seq IS NOT NULL,created_at_ms FROM memory_capture_jobs WHERE message_id=?1";
        let store = self.0.memory_store().unwrap();
        store
            .with_conn_for_test(|conn| {
                conn.query_row(sql, [id], |row| {
                    Ok(Row {
                        retry_at_ms: row.get(0)?,
                        error: row.get(1)?,
                        attempts: row.get(2)?,
                        failures: row.get(3)?,
                        is_complete: row.get(4)?,
                        created_at_ms: row.get(5)?,
                    })
                })
            })
            .unwrap()
    }

    /// The memories that explicit search serves: each one's id with its text.
    async fn stored(&self) -> Vec<(String, String)> {
        let read: Value = serde_json::from_str(&self.0.read_text("explicit_search").await).unwrap();
        let rows = read["rows"].as_array().unwrap().iter();
        let rows = rows.filter(|row| row["object"]["domain_id"] == "memory");
        rows.map(|row| {
            let id = row["object"]["object_id"].as_str().unwrap();
            (id.to_owned(), row.to_string())
        })
        .collect()
    }

    async fn holding(&self, words: &str) -> usize {
        let stored = self.stored().await;
        stored.iter().filter(|(_, row)| row.contains(words)).count()
    }
}

/// The kind of `work`, or the state of an answer that hands out none.
fn kind_of(work: &Value) -> &str {
    match work["system"].as_str() {
        Some(STATEMENT_READING_SYSTEM_PROMPT) => "reading",
        Some(STATEMENT_CHANGE_SYSTEM_PROMPT) => "changes",
        Some(_) => "extraction",
        None => work["state"].as_str().unwrap(),
    }
}

/// Ten give-backs in turn. Each leaves the source waiting, a second behind the first and twice as long behind each further
/// one, up to 128 seconds, and nothing of the source is handed out within the wait. No dispatch and no failure is
/// recorded, and the statement is stored once when a model answers.
#[tokio::test]
async fn a_reading_that_is_given_back_is_asked_again_behind_a_wait() {
    if let Some(said) = said_of_readings(stringify!(
        a_reading_that_is_given_back_is_asked_again_behind_a_wait
    )) {
        assert_eq!(said, [""; 0]);
        return;
    }
    let rig = Rig::start(None).await;
    rig.offer("typed", FIRST).await;
    let mut work = rig.next_is("reading").await;
    let mut waited_ms = Vec::new();
    for end in 0..10 {
        let before_ms = now_ms();
        rig.give_back(&work, end).await;
        let after_ms = now_ms();
        let wait_ms = (SECOND_MS << end).min(LONGEST_WAIT_MS);
        // A slow host does not outlast a short wait while the clock is set back. A long one is read as over then.
        let back_ms = if wait_ms < MINUTE_MS { MINUTE_MS } else { 0 };
        kernel::test_clock::step(-back_ms);
        rig.next_is("pending").await;
        let row = rig.row("typed");
        let waits_from = before_ms..=after_ms;
        assert!(
            waits_from.contains(&(row.retry_at_ms - wait_ms)),
            "end {end}: {row:?}"
        );
        assert_eq!((row.attempts, row.failures), (0, 0), "end {end}");
        assert_eq!(row.error.as_deref(), Some(GIVEN_BACK_AS[end % 2]));
        waited_ms.push(row.retry_at_ms - before_ms);
        kernel::test_clock::step(back_ms + wait_ms);
        work = rig.next_is("reading").await;
    }
    // The first issue, and each one behind the waits that together last less than a minute.
    let mut since_first_ms = 0;
    let behind_waits = waited_ms.iter().take_while(|wait_ms| {
        since_first_ms += **wait_ms;
        since_first_ms < MINUTE_MS
    });
    assert_eq!(1 + behind_waits.count(), 6, "{waited_ms:?}");
    rig.answer(&work).await;
    let work = rig.next_is("extraction").await;
    rig.answer(&work).await;
    assert_eq!(rig.holding(FIRST.trim_end_matches('.')).await, 1);
    let row = rig.row("typed");
    assert_eq!((row.attempts, row.failures, row.error), (1, 0, None));
    rig.0.shutdown().await;
}

/// A start of the daemon keeps the wait that is stored, and begins the count of the ends again.
#[tokio::test]
async fn a_start_of_the_daemon_keeps_the_wait_behind_a_reading() {
    if said_of_readings(stringify!(
        a_start_of_the_daemon_keeps_the_wait_behind_a_reading
    ))
    .is_some()
    {
        return;
    }
    let rig = Rig::start(None).await;
    rig.offer("typed", FIRST).await;
    for end in 0..8 {
        let work = rig.next_is("reading").await;
        rig.give_back(&work, end).await;
        if end < 7 {
            kernel::test_clock::step(LONGEST_WAIT_MS);
        }
    }
    let stored_ms = rig.row("typed").retry_at_ms;
    let rig = rig.start_again().await;
    rig.next_is("pending").await;
    assert_eq!(rig.row("typed").retry_at_ms, stored_ms);
    kernel::test_clock::step(LONGEST_WAIT_MS);
    let work = rig.next_is("reading").await;
    let before_ms = now_ms();
    rig.give_back(&work, 0).await;
    let first_wait = before_ms + SECOND_MS..=now_ms() + SECOND_MS;
    assert!(first_wait.contains(&rig.row("typed").retry_at_ms));
    rig.0.shutdown().await;
}

impl Rig {
    /// Gives the reading of `kind` back each time that it is issued, and steps the clock behind each wait, until a claim
    /// hands out something else, which it returns. That is the first claim at the bound or behind it.
    async fn give_back_until_given_up(&self, id: &str, kind: &str) -> Value {
        let created_at_ms = self.row(id).created_at_ms;
        for end in 0.. {
            let before_ms = now_ms() - created_at_ms;
            let work = self.next().await;
            let after_ms = now_ms() - created_at_ms;
            if kind_of(&work) != kind {
                assert!(after_ms >= BOUND_MS, "given up after {after_ms} ms");
                assert!(before_ms < BOUND_MS + LONGEST_WAIT_MS + MINUTE_MS);
                return work;
            }
            assert!(before_ms < BOUND_MS, "still issued after {before_ms} ms");
            self.give_back(&work, end).await;
            kernel::test_clock::step(self.row(id).retry_at_ms - now_ms());
        }
        unreachable!()
    }

    /// Answers `work`, the extraction of the source `id`, whose row then holds `error`.
    async fn completes(&self, id: &str, work: &Value, error: Option<&str>) {
        assert_eq!(kind_of(work), "extraction");
        self.answer(work).await;
        let row = self.row(id);
        assert!(row.is_complete);
        assert_eq!(row.error.as_deref(), error);
        self.next_is("ready").await;
    }
}

const READING_LINE: &str = "statement reading given up: no answer within six hours";
const CHANGE_LINE: &str = "change reading given up: no answer within six hours";

/// A reading that is given back until six hours have passed since its message was queued is given up. The log and the
/// message's row say so, and the message is extracted. With a statement to compare with, the change reading comes first:
/// no issue of that one was taken back.
#[tokio::test]
async fn a_reading_that_is_given_back_for_six_hours_is_given_up() {
    if let Some(said) = said_of_readings(stringify!(
        a_reading_that_is_given_back_for_six_hours_is_given_up
    )) {
        assert_eq!(said, [READING_LINE, READING_LINE]);
        return;
    }
    let rig = Rig::start(None).await;
    rig.offer("alone", "thanks, that works").await;
    let work = rig.give_back_until_given_up("alone", "reading").await;
    assert_eq!(rig.row("alone").error.as_deref(), Some("reading_given_up"));
    rig.completes("alone", &work, Some("reading_given_up"))
        .await;

    rig.state("first", FIRST).await;
    rig.offer("second", SECOND).await;
    let work = rig.give_back_until_given_up("second", "reading").await;
    assert_eq!(kind_of(&work), "changes");
    rig.answer(&work).await;
    let work = rig.next().await;
    rig.completes("second", &work, Some("reading_given_up"))
        .await;
    let old = rig.holding("wombat branch").await;
    assert_eq!((old, rig.holding("numbat branch").await), (0, 1));
    rig.0.shutdown().await;
}

/// The same for a change reading: the statement that was read is stored, and the delivered one stays.
#[tokio::test]
async fn a_change_reading_that_is_given_back_for_six_hours_is_given_up() {
    if let Some(said) = said_of_readings(stringify!(
        a_change_reading_that_is_given_back_for_six_hours_is_given_up
    )) {
        assert_eq!(said, [CHANGE_LINE]);
        return;
    }
    let rig = Rig::start(None).await;
    rig.state("first", FIRST).await;
    rig.offer("second", SECOND).await;
    let work = rig.next_is("reading").await;
    kernel::test_clock::step(3 * HOUR_MS);
    rig.answer(&work).await;
    let work = rig.give_back_until_given_up("second", "changes").await;
    rig.completes("second", &work, Some("change_reading_given_up"))
        .await;
    let old = rig.holding("wombat branch").await;
    assert_eq!((old, rig.holding("numbat branch").await), (1, 1));
    rig.0.shutdown().await;
}

/// A start of the daemon forgets that an issue was taken back, and does not begin the six hours again. Behind them the
/// reading is issued once more, and is given up where that issue is taken back.
#[tokio::test]
async fn a_start_of_the_daemon_does_not_begin_the_six_hours_again() {
    if let Some(said) = said_of_readings(stringify!(
        a_start_of_the_daemon_does_not_begin_the_six_hours_again
    )) {
        assert_eq!(said, [READING_LINE, READING_LINE]);
        return;
    }
    let mut rig = Rig::start(None).await;
    for (id, started_at_ms) in [("ahead", 5 * HOUR_MS), ("behind", 7 * HOUR_MS)] {
        rig.offer(id, FIRST).await;
        let work = rig.next_is("reading").await;
        rig.give_back(&work, 0).await;
        kernel::test_clock::step(started_at_ms);
        rig = rig.start_again().await;
        let work = rig.next_is("reading").await;
        rig.give_back(&work, 1).await;
        kernel::test_clock::step((6 * HOUR_MS - started_at_ms).max(MINUTE_MS));
        let work = rig.next().await;
        rig.completes(id, &work, Some("reading_given_up")).await;
    }
    rig.0.shutdown().await;
}

/// The harness leaves with a reading that was taken back once before, and the next claim comes behind the six hours. It
/// ends the lease first, and the claim behind the wait gives the reading up.
#[tokio::test]
async fn a_reading_held_by_a_harness_that_left_is_taken_back_ahead_of_the_bound() {
    if let Some(said) = said_of_readings(stringify!(
        a_reading_held_by_a_harness_that_left_is_taken_back_ahead_of_the_bound
    )) {
        assert_eq!(said, [READING_LINE, CHANGE_LINE]);
        return;
    }
    let rig = Rig::start(None).await;
    rig.state("first", FIRST).await;
    for (channel, kind) in [(7, "reading"), (8, "changes")] {
        rig.offer_on(channel, kind, SECOND).await;
        let mut work = rig.next_on(channel).await;
        if kind == "changes" {
            rig.answer_on(channel, &work).await;
            work = rig.next_on(channel).await;
        }
        assert_eq!(kind_of(&work), kind);
        rig.give_back_on(channel, &work, 0).await;
        kernel::test_clock::step(SECOND_MS);
        assert_eq!(kind_of(&rig.next_on(channel).await), kind);
        let route = RouteHandle { channel, epoch: 1 };
        rig.0.handler().route_gone(route).await;
        rig.0.bind_another(channel + 1, "pi").await;
        kernel::test_clock::step(BOUND_MS);

        let before_ms = now_ms();
        assert_eq!(kind_of(&rig.next_on(channel + 1).await), "pending");
        let row = rig.row(kind);
        let second_wait = before_ms + 2 * SECOND_MS..=now_ms() + 2 * SECOND_MS;
        assert!(second_wait.contains(&row.retry_at_ms), "{row:?}");
        assert_eq!(row.error.as_deref(), Some("cancelled"));
        kernel::test_clock::step(2 * SECOND_MS);
        let mut work = rig.next_on(channel + 1).await;
        if kind == "reading" {
            assert_eq!(kind_of(&work), "changes");
            rig.answer_on(channel + 1, &work).await;
            work = rig.next_on(channel + 1).await;
        }
        assert_eq!(kind_of(&work), "extraction");
        rig.answer_on(channel + 1, &work).await;
        assert!(rig.row(kind).is_complete);
    }
    rig.0.shutdown().await;
}

/// A change reading that was taken back and has nothing to compare with any more, or whose request has grown past the
/// prompt ceiling, is settled behind the six hours as ahead of them: no line, and no code.
#[tokio::test]
async fn a_change_reading_that_is_settled_behind_six_hours_is_not_given_up() {
    if let Some(said) = said_of_readings(stringify!(
        a_change_reading_that_is_settled_behind_six_hours_is_not_given_up
    )) {
        assert_eq!(said, [""; 0]);
        return;
    }
    for grows in [false, true] {
        let rig = Rig::start(None).await;
        rig.state("first", FIRST).await;
        // Each of these characters takes six bytes in the prompt.
        let filler = "\u{1}".repeat(if grows { (240 * 1024 - 1_000) / 6 } else { 0 });
        rig.offer("second", &format!("{SECOND}\n{filler}")).await;
        let work = rig.next_is("reading").await;
        rig.answer(&work).await;
        let work = rig.next_is("changes").await;
        rig.give_back(&work, 0).await;
        if grows {
            // Its own work comes while the other source waits.
            let long = format!(
                "We keep quokka notes {}.",
                "in the numbat ledger ".repeat(80)
            );
            rig.state("long", &long).await;
        } else {
            let [(delivered, _)] = &rig.stored().await[..] else {
                panic!("one statement is stored");
            };
            let stale = json!({"op": "disposition", "object_id": delivered, "event": "mark_stale"});
            let mut mark = commit_request(rig.0.project(), "mark", "mark", vec![stale]);
            mark["source_kind"] = json!("user");
            mark["intent"]["actor"] = json!("user:pi");
            mark["intent"]["cause"] = json!("/eidnara-memory-mark");
            let marked = rig.0.call(mark).await;
            assert_eq!(marked["state"]["kind"], "available", "{marked}");
        }
        kernel::test_clock::step(BOUND_MS);
        let work = rig.next().await;
        rig.completes("second", &work, None).await;
        rig.0.shutdown().await;
    }
}
