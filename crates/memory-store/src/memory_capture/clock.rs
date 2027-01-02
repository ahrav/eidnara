//! What the ages of the capture queue leave out: the time by which the system's clock was set.
//!
//! A row holds that clock's time at its arrival. A clock that is set forward behind it makes the row look older than it
//! is. The stamp stays, since others read it for when a message came, and the store keeps beside the rows by how much
//! the clock was set and which of them stood then.

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use storage::GuardedConn;

use super::CAPTURE_EXPIRY_MAX_STEP_MS;
use crate::{MemoryStore, ModuleMeta, keep_row_of_no_session};

/// The row of [`CaptureClock`]. No session has this key, as none has that of the capture switch's mark.
const CAPTURE_CLOCK_ROW: &str = "eidnara\0capture-clock";
/// The system's clock and the time since the boot run apart by more than this only where the clock was set.
const SET_MS: i64 = 60_000;
/// How long the clock can go on before the store keeps a later time of it.
const SEEN_MS: i64 = 60 * 60 * 1000;
/// The changes that the record holds: a machine that is off each night adds one a day.
const MAX_SET: usize = 64;
/// How far back what the user said is still taken where no pass has taken it yet.
pub const SAID_MAX_AGE_MS: i64 = 48 * 60 * 60 * 1000;

/// What the store remembers of the system's clock, in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CaptureClock {
    /// The name that the system gives its boot, and when that began by the clock as it was last set. Empty where the
    /// system tells no time since its boot.
    boot: String,
    began_ms: i64,
    /// The last time of the clock that was kept.
    seen_ms: i64,
    /// For each time that the clock was set the highest row of the queue that stood then, and by how much it was set.
    set: Vec<(i64, i64)>,
    /// When the clock was first read as it is set now, inside this boot.
    #[serde(default)]
    from_ms: Option<i64>,
    /// The clock as it was set ahead of each change inside a boot, no longer than [`SAID_MAX_AGE_MS`] ago: from when to when
    /// by itself, and when the change was by the clock of today.
    #[serde(default)]
    earlier: Vec<[i64; 3]>,
}

/// See [`MemoryStore::said_lately`].
pub struct SaidLately {
    now_ms: i64,
    earlier: Vec<[i64; 3]>,
}

impl SaidLately {
    /// Where nobody knows of a change of the clock.
    pub fn by_one_clock(now_ms: i64) -> Self {
        let earlier = Vec::new();
        Self { now_ms, earlier }
    }

    /// What was said ahead of a change of the clock bears the time of the clock as it was then, so it goes by that one, as far
    /// back as the store has read it.
    pub fn holds(&self, time_ms: i64) -> bool {
        let over_ms = self.now_ms.saturating_sub(SAID_MAX_AGE_MS);
        let by_it = |[from_ms, until_ms, at_ms]: &[i64; 3]| {
            let over_ms = over_ms.saturating_add(until_ms.saturating_sub(*at_ms));
            (*from_ms.max(&over_ms)..=*until_ms).contains(&time_ms)
        };
        time_ms >= over_ms || self.earlier.iter().any(by_it)
    }
}

/// The row's text: that of a session with no state, which every reader of the table can read, and the record.
#[derive(Serialize)]
struct ClockRow<'a> {
    #[serde(flatten)]
    meta: ModuleMeta,
    capture_clock: &'a CaptureClock,
}

impl CaptureClock {
    /// The clock reads `now_ms`, `up_ms` behind the start of `boot`, and the rows of the queue go from `lowest` to
    /// `highest`. Between two boots nothing tells how long the machine was off from how far its clock was set, so all of
    /// that time counts as set: a row can then wait longer than its age says, and none goes ahead of it. The same holds for
    /// a long step where there is no `up_ms`.
    fn read(&mut self, boot: &str, up_ms: Option<i64>, now_ms: i64, [lowest, highest]: [i64; 2]) {
        let step_ms = now_ms.saturating_sub(self.seen_ms);
        let is_same_boot = self.boot == boot;
        let began_ms = match up_ms {
            Some(up_ms) => now_ms.saturating_sub(up_ms),
            None if (0..=CAPTURE_EXPIRY_MAX_STEP_MS).contains(&step_ms) => self.began_ms,
            None => self.began_ms.saturating_add(step_ms),
        };
        let set_ms = began_ms.saturating_sub(if is_same_boot {
            self.began_ms
        } else {
            self.seen_ms
        });
        // A number above the highest row is free again, and the next row to have it did not stand then.
        self.set
            .iter_mut()
            .for_each(|(row, _)| *row = highest.min(*row));
        self.set.retain(|(row, _)| *row >= lowest);
        let is_set = set_ms.saturating_abs() > SET_MS;
        let from_ms = *self.from_ms.get_or_insert(now_ms);
        if is_set && is_same_boot {
            for [_, _, at_ms] in &mut self.earlier {
                *at_ms = at_ms.saturating_add(set_ms);
            }
            let until_ms = now_ms.saturating_sub(set_ms).saturating_add(SET_MS);
            self.earlier.push([from_ms, until_ms, now_ms]);
        }
        self.earlier
            .retain(|[_, _, at_ms]| now_ms.saturating_sub(*at_ms) < SAID_MAX_AGE_MS);
        if self.earlier.len() > MAX_SET {
            self.earlier.remove(0);
        }
        if is_set && highest >= lowest {
            self.set.push((highest, set_ms));
        }
        if self.set.len() > MAX_SET {
            // The rows between the two oldest then count the older one too, so they wait longer and none goes sooner.
            let (_, oldest) = self.set.remove(0);
            self.set[0].1 = self.set[0].1.saturating_add(oldest.max(0));
        }
        if is_set || !is_same_boot {
            (self.boot, self.began_ms, self.seen_ms) = (boot.to_owned(), began_ms, now_ms);
            self.from_ms = Some(now_ms);
            (self.boot, self.began_ms, self.seen_ms) = (boot.to_owned(), began_ms, now_ms);
        } else if !(0..SEEN_MS).contains(&step_ms) {
            self.seen_ms = now_ms;
        }
    }
}

impl MemoryStore {
    /// Reads the clock at `now_ms` and answers how far it was set behind which rows, as the JSON array of pairs that
    /// [`super::EXPIRED_SOURCES_SQL`] and the end of finished rows take. Each call that adds a row comes here ahead of it,
    /// so a row has its stamp by the clock as it was set last. A record that cannot be read counts as none.
    pub(super) fn capture_clock(
        &self,
        tx: &GuardedConn<'_>,
        now_ms: i64,
    ) -> rusqlite::Result<String> {
        let (kept, clock) = self.read_clock(tx, now_ms)?;
        let set = serde_json::to_string(&clock.set).expect("pairs serialize");
        if kept.as_ref() != Some(&clock) {
            let row = ClockRow {
                meta: ModuleMeta::default(),
                capture_clock: &clock,
            };
            keep_row_of_no_session(tx, CAPTURE_CLOCK_ROW, &row)?;
        }
        Ok(set)
    }

    /// Tells of a time of the clock whether it lies in the last [`SAID_MAX_AGE_MS`]. This writes nothing, and a store that
    /// does not answer knows of no change of the clock.
    pub fn said_lately(&self, now_ms: i64) -> SaidLately {
        let clock = (self.inner).with_conn(|conn| self.read_clock(conn, now_ms));
        let earlier = clock.map_or_else(|_| Vec::new(), |(_, clock)| clock.earlier);
        SaidLately { now_ms, earlier }
    }

    /// The record that is kept, and the one that stands at `now_ms`.
    fn read_clock(
        &self,
        tx: &GuardedConn<'_>,
        now_ms: i64,
    ) -> rusqlite::Result<(Option<CaptureClock>, CaptureClock)> {
        let kept: Option<String> = tx
            .prepare_cached(
                "SELECT json_extract(meta,'$.capture_clock') FROM cache_state WHERE session_id=?1",
            )?
            .query_row([CAPTURE_CLOCK_ROW], |row| row.get(0))
            .optional()?
            .flatten();
        let kept = kept.and_then(|kept| serde_json::from_str::<CaptureClock>(&kept).ok());
        let rows = tx
            .prepare_cached("SELECT COALESCE((SELECT MIN(rowid) FROM memory_capture_jobs),1),COALESCE((SELECT MAX(rowid) FROM memory_capture_jobs),0)")?
            .query_row([], |row| Ok([row.get(0)?, row.get(1)?]))?;
        let (boot, up_ms) = self
            .since_boot(now_ms)
            .map_or_else(Default::default, |(boot, up_ms)| (boot, Some(up_ms)));
        let mut clock = match &kept {
            Some(kept) => kept.clone(),
            None => {
                // Rows with no record are those of an earlier build. Nothing tells what passed since the last of them.
                // A damaged stamp tells nothing either, and ends no hand-in.
                let newest = tx.query_row(
                    "SELECT MAX(MAX(created_at_ms,COALESCE(abandoned_at_ms,0))) FROM memory_capture_jobs",
                    [],
                    |row| row.get::<_, Option<i64>>(0),
                );
                let newest = newest.ok().flatten().unwrap_or(now_ms);
                let since_ms = now_ms.saturating_sub(newest);
                let is_long = since_ms > CAPTURE_EXPIRY_MAX_STEP_MS;
                CaptureClock {
                    boot: boot.clone(),
                    began_ms: now_ms.saturating_sub(up_ms.unwrap_or(0)),
                    seen_ms: now_ms,
                    set: is_long.then_some((rows[1], since_ms)).into_iter().collect(),
                    from_ms: Some(now_ms),
                    earlier: Vec::new(),
                }
            }
        };
        clock.read(&boot, up_ms, now_ms, rows);
        Ok((kept, clock))
    }

    /// The name of this boot of the system, and for how long it has run, its sleeps too: no clock that is set moves it.
    #[cfg(not(any(test, feature = "test-support")))]
    fn since_boot(&self, _now_ms: i64) -> Option<(String, i64)> {
        system_boot()
    }

    /// In a test the time since the boot goes on with the caller's clock, but for what [`Self::set_boot_for_test`] says.
    #[cfg(any(test, feature = "test-support"))]
    fn since_boot(&self, now_ms: i64) -> Option<(String, i64)> {
        let boot = self.boot_for_test.lock().expect("the boot of a test");
        (boot.as_ref()).map(|(name, began_ms)| (name.clone(), now_ms - began_ms))
    }

    /// Has the system's boot be `name`, begun at `began_ms` by the caller's clock. A test that sets that clock moves this
    /// time with it, and one that lets time pass does not. `None` is a system that tells neither.
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_boot_for_test(&self, boot: Option<(&str, i64)>) {
        *self.boot_for_test.lock().expect("the boot of a test") =
            boot.map(|(name, began_ms)| (name.to_owned(), began_ms));
    }
}

#[cfg_attr(feature = "test-support", allow(dead_code))]
fn system_boot() -> Option<(String, i64)> {
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    let up = std::fs::read_to_string("/proc/uptime").ok()?;
    let seconds: f64 = up.split_whitespace().next()?.parse().ok()?;
    Some((boot.trim().to_owned(), (seconds * 1_000.0) as i64))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    use crate::memory_capture::{CaptureEnqueue, CaptureSource, OperatorAct};

    const HOUR_MS: i64 = 60 * 60 * 1000;
    const DAY_MS: i64 = 24 * HOUR_MS;
    const RIGHT: i64 = 1_000 * DAY_MS;

    /// A store whose system began its boot a day ahead of `now_ms`.
    fn store(path: &std::path::Path, now_ms: i64) -> MemoryStore {
        let store = MemoryStore::open_for_test(path, "capture");
        store.set_boot_for_test(Some(("first", now_ms - DAY_MS)));
        store
    }

    /// Hands in a message of its own; answers whether its words are new to the queue.
    fn offer(store: &MemoryStore, message_id: &str, now_ms: i64) -> bool {
        let source = CaptureSource {
            project: "/project",
            harness: "pi",
            session_id: "session",
            message_id,
            role: "user",
            text: "A made-up rule of the project.",
        };
        match store.enqueue_memory_capture(source, now_ms).unwrap() {
            CaptureEnqueue::Accepted { replayed, .. } => !replayed,
            other => panic!("{other:?}"),
        }
    }

    /// Lets `hours` pass from `now_ms` on, the last three with the daemon's pass and a harness that asks for work.
    fn hours(store: &MemoryStore, now_ms: i64, hours: i64) -> i64 {
        for hour in 0.max(hours - 3)..=hours {
            let at = now_ms + hour * HOUR_MS;
            store.pending_memory_captures("/project", "pi", at).unwrap();
            store.sweep_memory_captures(at).unwrap();
        }
        now_ms + hours * HOUR_MS
    }

    /// The message's words, where the queue still has its row.
    fn words(store: &MemoryStore, message_id: &str) -> Option<String> {
        store
            .with_conn_for_test(|conn| {
                let sql = "SELECT text FROM memory_capture_jobs WHERE message_id=?1";
                conn.query_row(sql, [message_id], |row| row.get(0))
                    .optional()
            })
            .unwrap()
    }

    fn waits(store: &MemoryStore, message_id: &str) -> bool {
        words(store, message_id).is_some_and(|words| !words.is_empty())
    }

    fn finish(store: &MemoryStore, message_id: &str) {
        store
            .with_fenced_conn_for_test(|conn| {
                let sql = "UPDATE memory_capture_jobs SET commit_seq=1,text='' WHERE message_id=?1";
                conn.execute(sql, [message_id])
            })
            .unwrap();
    }

    /// What stands between the hand-in and the clock that is set right.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Between {
        Nothing,
        AStop,
        AnotherBoot,
    }

    /// The store behind `between`, an hour behind the hand-in, where the clock that was set reads `now_ms`.
    fn set_right(
        store: MemoryStore,
        path: &std::path::Path,
        between: Between,
        now_ms: i64,
    ) -> MemoryStore {
        let store = match between {
            Between::Nothing => store,
            _ => {
                drop(store);
                MemoryStore::open_for_test(path, "capture")
            }
        };
        store.set_boot_for_test(Some(match between {
            Between::AnotherBoot => ("second", now_ms - HOUR_MS / 2),
            _ => ("first", now_ms - HOUR_MS - DAY_MS),
        }));
        store
    }

    /// A message comes while the clock is behind, and two came ahead of it: one is finished by then, and one was cleared by
    /// an operator's delete while it waited. The clock is set right, in the running daemon, while it was stopped or ahead
    /// of its next boot. Then hours pass. The message waits with its words, and the two are known when they are handed in
    /// again, so what was deleted does not come back. By the time that has passed since they go at their own ages: the
    /// message behind seven days in which a harness asks, the two behind 30. Rejects an age by the stamp alone, which ends
    /// all three at the second prune, and one that no time ends.
    #[test]
    fn a_clock_that_is_set_right_makes_nothing_older() {
        for between in [Between::Nothing, Between::AStop, Between::AnotherBoot] {
            for behind_ms in [8 * DAY_MS, 31 * DAY_MS, 9_000 * DAY_MS] {
                let case = format!("{between:?}, {behind_ms}");
                let dir = tempfile::tempdir().unwrap();
                let behind = RIGHT * 10 - behind_ms;
                let store = store(dir.path(), behind);
                offer(&store, "finished", behind);
                finish(&store, "finished");
                offer(&store, "deleted", behind);
                let (delete, soon) = (
                    OperatorAct::Delete,
                    Instant::now() + Duration::from_secs(60),
                );
                let deleted =
                    store.abandon_captures_of_project("/project", delete, behind, soon, &|| false);
                assert!(deleted.unwrap());
                assert!(!waits(&store, "deleted"), "enabling state");
                offer(&store, "waits", behind + HOUR_MS);
                let right = behind + HOUR_MS + behind_ms;
                let store = set_right(store, dir.path(), between, right);
                offer(&store, "later", right);

                let now = hours(&store, right, 7 * 24 - 2);
                assert!(waits(&store, "waits"), "{case}");
                let known =
                    |now| ["finished", "deleted"].map(|message| !offer(&store, message, now));
                assert_eq!(known(now), [true; 2], "{case}");
                let now = hours(&store, now, 4);
                assert!(!waits(&store, "waits"), "{case}: at seven days");
                assert!(!waits(&store, "later"), "{case}: as the one behind it");

                let now = hours(&store, now, 23 * 24 - 4);
                assert_eq!(known(now), [true; 2], "{case}: ahead of 30 days");
                let now = hours(&store, now, 5);
                assert_eq!(known(now), [false; 2], "{case}: behind them");
            }
        }
    }

    /// The clock stands 400 days ahead at a hand-in and is set back. The message goes at seven days of the time that
    /// passed, and no sooner. So does one that came ahead of both changes. One that a user took back while the clock was
    /// right again is known for its 30 days, though its stamp at the hand-in was ahead. Rejects a stamp ahead of the clock
    /// that holds its words for 400 days, and a clock set back that ends what came by it at once.
    #[test]
    fn a_clock_that_is_set_back_drops_nothing_and_holds_nothing_for_good() {
        const AHEAD: i64 = 400 * DAY_MS;
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path(), RIGHT);
        offer(&store, "ahead of both", RIGHT);
        store.set_boot_for_test(Some(("first", RIGHT - DAY_MS + AHEAD)));
        offer(&store, "waits", RIGHT + AHEAD);
        offer(&store, "ended", RIGHT + AHEAD);
        store.set_boot_for_test(Some(("first", RIGHT - DAY_MS)));
        let end = "UPDATE memory_capture_jobs SET abandoned_at_ms=?1,text='',last_error='dropped_by_user' WHERE message_id='ended'";
        store
            .with_fenced_conn_for_test(|conn| conn.execute(end, [RIGHT]))
            .unwrap();

        let now = hours(&store, RIGHT, 7 * 24);
        assert!(waits(&store, "ahead of both") && waits(&store, "waits"));
        let now = hours(&store, now, 2);
        assert!(!waits(&store, "ahead of both") && !waits(&store, "waits"));
        let now = hours(&store, now, 23 * 24 - 2);
        assert!(!offer(&store, "ended", now), "known for 30 days");
        hours(&store, now, 3);
        assert_eq!(words(&store, "ended"), None);
    }

    /// The clock is set back by 50 minutes, too little for a prune of its own, and a message comes ahead of the next one. It
    /// waits its whole seven days, and one that came ahead of the change no longer than that. Rejects a store that looks at
    /// the clock at its prunes alone: it takes the message for one that stood by then, and drops it 50 minutes early. Rejects
    /// one that passes over so small a change too.
    #[test]
    fn what_comes_behind_a_change_has_no_part_in_it() {
        const MINUTE_MS: i64 = 60_000;
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path(), RIGHT);
        offer(&store, "first", RIGHT);
        store.set_boot_for_test(Some(("first", RIGHT - DAY_MS - 50 * MINUTE_MS)));
        let back = RIGHT - 49 * MINUTE_MS;
        offer(&store, "behind it", back);
        let now = hours(&store, back, 7 * 24);
        assert!(waits(&store, "behind it") && !waits(&store, "first"));
        hours(&store, now, 1);
        assert!(!waits(&store, "behind it"));
    }

    /// The rows that stood when the clock was set are deleted, and the next message takes the number of one of them. What
    /// was true of that row is not true of it: it goes at its own seven days. Rejects a record that outlives its rows, which
    /// here holds the message for 31 days more.
    #[test]
    fn a_number_that_is_taken_anew_has_no_part_in_an_earlier_change() {
        let dir = tempfile::tempdir().unwrap();
        let first = store(dir.path(), RIGHT - 31 * DAY_MS);
        for message in ["stays", "goes"] {
            offer(&first, message, RIGHT - 31 * DAY_MS);
        }
        first.set_boot_for_test(Some(("first", RIGHT - DAY_MS)));
        first.sweep_memory_captures(RIGHT).unwrap();
        first
            .with_fenced_conn_for_test(|conn| {
                conn.execute(
                    "DELETE FROM memory_capture_jobs WHERE message_id='goes'",
                    [],
                )
            })
            .unwrap();
        drop(first);
        let store = store(dir.path(), RIGHT);
        offer(&store, "takes its number", RIGHT);
        let rows: Vec<i64> = store
            .with_conn_for_test(|conn| {
                conn.prepare("SELECT rowid FROM memory_capture_jobs ORDER BY rowid")?
                    .query_map([], |row| row.get(0))?
                    .collect()
            })
            .unwrap();
        assert_eq!(rows, [1, 2], "enabling state");
        hours(&store, RIGHT, 7 * 24 + 2);
        assert!(!waits(&store, "takes its number"));
    }

    /// A system that tells no time since its boot. What passes in steps that a running daemon can take counts, and a longer
    /// one does not. Rejects one that drops a message behind such a step, and one under which nothing ages.
    #[test]
    fn without_a_time_since_the_boot_a_long_step_makes_nothing_older() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        store.set_boot_for_test(None);
        offer(&store, "waits", RIGHT - 31 * DAY_MS);
        let hourly = |now: i64, count: i64| (0..count).fold(now, |now, _| hours(&store, now, 1));
        let now = hourly(RIGHT, 7 * 24 - 2);
        assert!(waits(&store, "waits"));
        hourly(now, 4);
        assert!(!waits(&store, "waits"));
    }

    /// An earlier build queued a message while the clock was behind and kept no record of it. The first start of this build
    /// finds the clock set right, or a month gone by: it cannot tell, and the message waits its seven days from there.
    #[test]
    fn a_queue_with_no_record_of_the_clock_is_no_older_than_its_newest_row() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path(), RIGHT);
        offer(&store, "waits", RIGHT - 31 * DAY_MS);
        store
            .with_fenced_conn_for_test(|conn| {
                conn.execute(
                    "DELETE FROM cache_state WHERE session_id=?1",
                    [CAPTURE_CLOCK_ROW],
                )
            })
            .unwrap();
        store.sweep_memory_captures(RIGHT).unwrap();
        let now = hours(&store, RIGHT, 7 * 24 - 2);
        assert!(waits(&store, "waits"));
        hours(&store, now, 4);
        assert!(!waits(&store, "waits"));
    }

    /// A record that cannot be read ends no hand-in, also beside a stamp that is none, and the next one stands in its place.
    #[test]
    fn a_damaged_record_of_the_clock_ends_no_hand_in() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path(), RIGHT);
        offer(&store, "first", RIGHT);
        for damage in [r#"{"capture_clock":{"boot":7}}"#, "{}"] {
            store
                .with_fenced_conn_for_test(|conn| {
                    let sql = "UPDATE cache_state SET meta=?1 WHERE session_id=?2";
                    conn.execute(sql, [damage, CAPTURE_CLOCK_ROW])
                })
                .unwrap();
            let stamp = |at: &str| {
                let sql = format!(
                    "UPDATE memory_capture_jobs SET created_at_ms={at} WHERE message_id='first'"
                );
                store
                    .with_fenced_conn_for_test(|conn| conn.execute(&sql, []))
                    .unwrap();
            };
            stamp("'no time'");
            assert!(offer(&store, damage, RIGHT));
            stamp(&RIGHT.to_string());
            store.set_boot_for_test(Some(("first", RIGHT - DAY_MS)));
            hours(&store, RIGHT, 2);
            assert!(waits(&store, damage));
        }
    }

    /// A machine is on for an hour a day, and a message comes each time. The record holds 64 changes of the 100, and the
    /// messages wait on. The first goes once the machine ran for its seven days. Rejects a record that grows with each
    /// night, and one that forgets the oldest, by which the first message is months old at the next prune.
    #[test]
    fn the_record_holds_no_more_than_64_changes_and_forgets_none() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path(), RIGHT);
        offer(&store, "first", RIGHT);
        let mut now = RIGHT;
        for day in 1..=100 {
            now = RIGHT + day * DAY_MS;
            store.set_boot_for_test(Some((&format!("boot {day}"), now)));
            for at in [now, now + HOUR_MS] {
                store.pending_memory_captures("/project", "pi", at).unwrap();
                store.sweep_memory_captures(at).unwrap();
            }
            offer(&store, &format!("day {day}"), now + HOUR_MS);
        }
        let changes: i64 = store
            .with_conn_for_test(|conn| {
                let sql = "SELECT json_array_length(meta,'$.capture_clock.set') FROM cache_state WHERE session_id=?1";
                conn.query_row(sql, [CAPTURE_CLOCK_ROW], |row| row.get(0))
            })
            .unwrap();
        assert_eq!(changes, 64);
        let now = hours(&store, now + HOUR_MS, 7 * 24 - 101);
        assert!(waits(&store, "first"));
        hours(&store, now, 3);
        assert!(!waits(&store, "first") && waits(&store, "day 100"));
    }

    /// What was said ahead of a change of the clock goes by the clock as it was then, until it is 48 hours old. Of older times
    /// none passes behind the change, neither those ahead of the first reading nor those between the two clocks. The time
    /// between two boots is no change: for that long the machine can have been off. Rejects an age by the stamp alone, a
    /// bound that reaches back by the change for every time, and one that does not end.
    #[test]
    fn what_was_said_goes_by_the_clock_as_it_was_set_then() {
        const MINUTE_MS: i64 = 60_000;
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path(), RIGHT - 5 * DAY_MS);
        offer(&store, "first", RIGHT - 5 * DAY_MS);
        let set = |by_ms: i64| store.set_boot_for_test(Some(("first", RIGHT - 6 * DAY_MS + by_ms)));
        let lately = |now_ms: i64, times: [i64; 5]| {
            let lately = store.said_lately(now_ms);
            times.map(|time_ms| lately.holds(time_ms))
        };
        // Typed 47 hours, 49 hours and an hour ahead of the change, and two times between the clocks.
        let times = [
            47 * HOUR_MS,
            49 * HOUR_MS,
            HOUR_MS,
            -2 * MINUTE_MS,
            2 * MINUTE_MS - DAY_MS,
        ];
        let times = times.map(|ago_ms| RIGHT - ago_ms);
        assert_eq!(lately(RIGHT, times), [true, false, true, true, true]);
        set(3 * DAY_MS);
        let now = RIGHT + 3 * DAY_MS;
        let young = [true, false, true, false, false];
        assert_eq!(lately(now, times), young, "ahead of a prune");
        store.sweep_memory_captures(now).unwrap();
        assert_eq!(lately(now, times), young);
        let later = now + 2 * HOUR_MS;
        assert_eq!(lately(later, times), [false, false, true, false, false]);
        // A second change, by two days: the first is two hours ago all the same.
        set(5 * DAY_MS);
        assert_eq!(
            lately(later + 2 * DAY_MS, times),
            [false, false, true, false, false]
        );
        store.sweep_memory_captures(later + 2 * DAY_MS).unwrap();
        assert_eq!(lately(later + 4 * DAY_MS, times), [false; 5]);

        let off = later + 10 * DAY_MS;
        store.sweep_memory_captures(off).unwrap();
        store.set_boot_for_test(Some(("second", off + 3 * DAY_MS)));
        store.sweep_memory_captures(off + 3 * DAY_MS).unwrap();
        let before = [0, HOUR_MS, 2 * HOUR_MS, DAY_MS, 2 * DAY_MS].map(|ago_ms| off - ago_ms);
        assert_eq!(lately(off + 3 * DAY_MS, before), [false; 5], "a night off");
    }

    /// The record is the one row of its table where no session of a harness stands. The next opening does not take it for a
    /// write of the year 1970 and tell the operator of a clock that disagrees.
    #[test]
    fn the_record_alone_is_no_recorded_write() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path(), RIGHT);
        offer(&store, "first", RIGHT);
        let pruned = store.prune_transform_session_roots(Some(RIGHT)).unwrap();
        assert!(
            matches!(pruned, crate::TransformRootPrune::Pruned(0)),
            "{pruned:?}"
        );
    }

    /// The system tells its boot and the time since, in milliseconds, and the two agree with what it says elsewhere.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_system_tells_its_boot_and_the_time_since() {
        let (boot, up_ms) = system_boot().unwrap();
        assert_eq!(boot.len(), 36, "{boot}");
        let stat = std::fs::read_to_string("/proc/stat").unwrap();
        let began = stat.lines().find_map(|line| line.strip_prefix("btime "));
        let began_ms = began.unwrap().trim().parse::<i64>().unwrap() * 1_000;
        let now_ms = crate::current_time_ms();
        assert!(
            (now_ms - up_ms - began_ms).abs() < 5_000,
            "{up_ms} ms since {began_ms}"
        );
    }
}
