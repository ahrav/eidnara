//! The user's switch of capture, as one answer for every session.
//!
//! What is said while capture is off is not read later either, whichever session it was said in, and a harness offers
//! again what a session said before. So the daemon keeps one mark for the user ([`memory_store::CaptureMark`]): when
//! capture was last seen off, and behind that, when it came on again. Each session, and each fork of one, is read from
//! that time on. A yes also reads nothing that bears a time at or before the last change of the file, whether or not a look
//! met a no ahead of it. That time stands in the look's answer alone, since a time in the mark leaves every message that
//! gives none unread.
//!
//! The looks at the user's file run one at a time ([`UserConsent`]), and the lock here takes in what they found in the
//! same order. No time of the clock says which look came first. The store holds what a look changed before a yes of that
//! look is out.
//!
//! A look that the file does not answer in time finds nothing and leaves nothing, also where the answer comes in the end.
//! What was asked for waits, and the harness offers its messages again.
//!
//! What this cannot see: a no that no look has met, which one that nobody could read is too, where the message gives no
//! time, or where the file was taken away behind it or gave its place to one of an earlier change. Neither can it see that
//! a directory, a disk or a link that another link leads through was put in the place of another, where the file in it is
//! newer than the last no. A no that the store did not take is lost where the daemon ends ahead of the next look. Where the
//! clock is set back, what is said until it has caught up with the time that stands, or with the file's last change, is not
//! read, and a message of the time that capture was off, whose time is later than these, can be. A file system that stamps
//! by the clock of another host moves both by the difference.

use std::ffi::OsString;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use memory_store::{CaptureMark, MemoryStore};
use serde_json::json;

use super::{USER_FILE_ANSWERS, UserConsent};
use crate::config::{
    CaptureConsent, CaptureModels, CaptureSetting, Changed, SessionKeys, SummaryWord,
};
use crate::dispatch::PreparedOutcome;
use crate::{now_ms, respond};

/// How long a [`UserConsent`] waits for a look, for the line of who tells that one gave no answer.
pub(crate) const LOOK_ANSWERS_WITHIN: Duration = USER_FILE_ANSWERS;

/// How long a session that was opened with capture off has no look made behind one that found a no.
const LOOKS_AGAIN_AFTER_MS: i64 = 60 * 1_000;

/// What capture may do at the moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CaptureWord {
    /// The file did not answer in time.
    #[default]
    Unanswered,
    /// `unread` says that the file gives no object, so that nobody can know what the user wants.
    No { unread: bool },
    /// The messages that may be read, and the models that may read them. One look has found both, so no version of the file
    /// that said yes to the one lends it to the other.
    Yes {
        read_from: ReadFrom,
        models: CaptureModels,
    },
    /// The file says yes, and the store did not say from when on.
    Failed,
}

/// Which messages are read: those said later than both times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadFrom {
    /// When capture came on again behind a no, by the mark. Absent where capture was never seen off.
    since_ms: Option<i64>,
    /// By when the last change of the user's file was over. Absent where nothing shows a change.
    changed_ms: Option<i64>,
    is_untold: bool,
}

impl ReadFrom {
    /// Whether a message said at `said_at_ms` is read. One whose harness gives no time is not where capture was seen off.
    pub(crate) fn takes(self, said_at_ms: Option<i64>) -> bool {
        match said_at_ms {
            Some(said) => self.since_ms.max(self.changed_ms) < Some(said),
            None => self.since_ms.is_none(),
        }
    }

    /// When capture came on again behind a no, where the user has not been told yet. Their own edit is not the only way to
    /// that: a file that is gone is a yes too, and so is one of the other name, or another hand's edit. The daemon cannot
    /// tell these apart, so each is told.
    pub(crate) fn untold_since(self) -> Option<i64> {
        self.since_ms.filter(|_| self.is_untold)
    }
}

impl CaptureWord {
    pub(crate) fn is_yes(&self) -> bool {
        self.models().is_some()
    }

    /// The models that the file names, where it says yes.
    pub(crate) fn models(&self) -> Option<&CaptureModels> {
        match self {
            Self::Yes { models, .. } => Some(models),
            _ => None,
        }
    }

    /// This word for a session with `keys`: no yes where the file names a model by now that would read its text under a
    /// key that is not the session's.
    fn for_session(self, keys: &SessionKeys) -> Self {
        if (self.models()).is_some_and(|models| models.hold_back(keys)) {
            return Self::No { unread: false };
        }
        self
    }

    /// What a call of capture answers where this is no yes. A file that gives no object has said nothing of what the user
    /// wants, so the answer tells it, and a harness can tell the user. A store that fails is no wish of the user's.
    pub(crate) fn refusal(&self) -> PreparedOutcome {
        respond(match self {
            Self::No { unread: true } => json!({"state":"disabled","unread":true}),
            Self::Failed => json!({"state":"store_failed"}),
            _ => json!({"state":"disabled"}),
        })
    }
}

impl UserConsent<CaptureWord> {
    /// This consent as it holds for a session with `keys`.
    pub(crate) fn for_session(&self, keys: &SessionKeys) -> Self {
        let (consent, keys) = (self.clone(), keys.clone());
        Self(Arc::new(move || consent.word().for_session(&keys)))
    }
}

/// The mark behind a yes of the file, which was last `changed` then, by a look that ended at `now_ms`.
///
/// Behind a no, capture came on with the change where that was stamped later than the no, and it is read from when that
/// change was over. A change that was not put another file in the place, at a time that nobody knows, so the look's own
/// time stands for it. So it does where `eidnara.jsonc` had said the no and an `eidnara.json` says yes now: the first was
/// taken away, and nothing tells when. Where the clock was set back, a message of the time that capture was off can bear a
/// later time than these, so the mark never goes behind the last no or behind what stood.
fn behind_a_yes(mark: CaptureMark, in_jsonc: bool, changed: Changed, now_ms: i64) -> CaptureMark {
    let came_on = mark.off_ms.map(|off| {
        let is_later = off < changed.stamped_ms && (in_jsonc || !mark.off_by_jsonc);
        let on = if is_later { changed.over_by_ms } else { now_ms };
        on.min(now_ms).max(off)
    });
    CaptureMark {
        on_since_ms: came_on.max(mark.on_since_ms),
        is_untold: mark.off_ms.is_some() || mark.is_untold,
        ..CaptureMark::default()
    }
}

pub(crate) struct CaptureSwitch {
    store: Arc<Mutex<Option<Arc<MemoryStore>>>>,
    /// A mark that the store did not take. It counts in the place of the stored one.
    unsaved: Mutex<Option<CaptureMark>>,
    /// When the last look began, where it found a no, and else a time that never was.
    last_no_ms: AtomicI64,
    /// Whether a look runs that a pass has started.
    is_looking: AtomicBool,
}

/// A look that a pass has started. The next one can start when this is dropped.
pub(crate) struct BackgroundLook(Arc<CaptureSwitch>);

impl Drop for BackgroundLook {
    fn drop(&mut self) {
        self.0.is_looking.store(false, Ordering::Release);
    }
}

impl CaptureSwitch {
    pub(crate) fn new(store: Arc<Mutex<Option<Arc<MemoryStore>>>>) -> Arc<Self> {
        Arc::new(Self {
            store,
            unsaved: Mutex::default(),
            last_no_ms: AtomicI64::new(i64::MIN),
            is_looking: AtomicBool::new(false),
        })
    }

    /// Whether a pass of a session that was opened with capture off has the file looked at: not within
    /// [`LOOKS_AGAIN_AFTER_MS`] since the last look that found a no, for it stands as long as no yes is seen. Behind a yes,
    /// and behind a look without an answer, the next pass can be the only one that meets a no. A pass that comes while such
    /// a look runs starts none, so a disk that does not answer holds one thread and not one for each pass. It waits for
    /// nothing.
    pub(crate) fn begin_in_background(self: &Arc<Self>) -> Option<BackgroundLook> {
        let starts = self.is_due_at(now_ms()) && !self.is_looking.swap(true, Ordering::AcqRel);
        starts.then(|| BackgroundLook(Arc::clone(self)))
    }

    fn is_due_at(&self, now_ms: i64) -> bool {
        let last_no = self.last_no_ms.load(Ordering::Acquire);
        !(last_no..last_no.saturating_add(LOOKS_AGAIN_AFTER_MS)).contains(&now_ms)
    }

    /// Looks at the file by `says`, takes in what it found, and answers what capture may do. A look whose file took
    /// [`USER_FILE_ANSWERS`] or longer changes nothing, whatever it read. One that began late, for whoever had waited behind
    /// another, can still change the mark when he has given up.
    pub(crate) fn look(&self, says: impl FnOnce() -> CaptureSetting) -> CaptureWord {
        let (began, began_ms) = (Instant::now(), now_ms());
        let setting = says();
        if began.elapsed() >= USER_FILE_ANSWERS {
            return CaptureWord::Unanswered;
        }
        self.found_at(setting, began_ms, now_ms())
    }

    /// A look can last, and the user can change the file behind its reading. So a no counts from when the look began, and
    /// a change that came behind it is a later one.
    fn found_at(&self, setting: CaptureSetting, began_ms: i64, now_ms: i64) -> CaptureWord {
        let last_no = match setting {
            CaptureSetting::No { .. } => began_ms,
            CaptureSetting::Yes { .. } => i64::MIN,
        };
        self.last_no_ms.store(last_no, Ordering::Release);
        self.take_in(|mark| match setting {
            CaptureSetting::No { in_jsonc, unread } => {
                let stands = mark.unwrap_or_default();
                let mark = CaptureMark {
                    off_ms: stands.off_ms.max(Some(began_ms)),
                    off_by_jsonc: in_jsonc,
                    is_untold: false,
                    ..stands
                };
                Ok((mark, CaptureWord::No { unread }))
            }
            CaptureSetting::Yes {
                in_jsonc,
                changed,
                models,
            } => {
                let mark = behind_a_yes(mark?, in_jsonc, changed, now_ms);
                let read_from = ReadFrom {
                    since_ms: mark.on_since_ms,
                    changed_ms: (changed != Changed::NEVER).then_some(changed.over_by_ms),
                    is_untold: mark.is_untold,
                };
                Ok((mark, CaptureWord::Yes { read_from, models }))
            }
        })
    }

    /// A harness has told its user that capture came on again at `since_ms`. One that came on at another time since is
    /// still to be told.
    pub(crate) fn told(&self, since_ms: i64) {
        self.take_in(|mark| {
            let mut mark = mark?;
            mark.is_untold &= mark.on_since_ms != Some(since_ms);
            Ok((mark, CaptureWord::Unanswered))
        });
    }

    /// Changes the mark by `change`, which is given what stands. A yes counts once the store holds its mark. Any other
    /// answer takes nothing, so it is given at once, and the next change brings its mark to the store.
    fn take_in(
        &self,
        change: impl FnOnce(Result<CaptureMark, String>) -> Result<(CaptureMark, CaptureWord), String>,
    ) -> CaptureWord {
        let mut unsaved = self.unsaved.lock().unwrap_or_else(PoisonError::into_inner);
        let store = self.store.lock().expect("store slot mutex").clone();
        let open = || {
            store
                .as_deref()
                .ok_or_else(|| "the store is not open".to_owned())
        };
        let failed = |error: String| {
            reportln!("daemon: the mark of the capture switch is not in the store: {error}");
            CaptureWord::Failed
        };
        let stored =
            open().and_then(|store| store.capture_mark().map_err(|error| error.to_string()));
        let stands = unsaved.map_or_else(|| stored.clone(), Ok);
        let (mark, word) = match change(stands) {
            Ok(changed) => changed,
            Err(error) => return failed(error),
        };
        if stored.as_ref() == Ok(&mark) {
            *unsaved = None;
            return word;
        }
        match open().and_then(|store| {
            store
                .keep_capture_mark(mark)
                .map_err(|error| error.to_string())
        }) {
            Ok(()) => {
                *unsaved = None;
                word
            }
            Err(error) if word.is_yes() => failed(error),
            Err(error) => {
                failed(error);
                *unsaved = Some(mark);
                word
            }
        }
    }
}

impl UserConsent<(CaptureWord, SummaryWord)> {
    /// What the user's file says of capture and of new summaries, by the file under the base directories that `base`
    /// names. One look finds both.
    pub(crate) fn of_user_file(
        base: impl Fn() -> (Option<OsString>, Option<OsString>) + Send + Sync + 'static,
        switch: &Arc<CaptureSwitch>,
    ) -> Self {
        let switch = Arc::clone(switch);
        Self::of_user_tier(
            base,
            move |held: &mut CaptureConsent, xdg_config_home, home| {
                let capture = switch.look(|| held.says(xdg_config_home, home));
                (capture, held.summaries())
            },
        )
    }

    pub(crate) fn of_capture(&self) -> UserConsent<CaptureWord> {
        let both = self.clone();
        UserConsent(Arc::new(move || both.word().0))
    }

    pub(crate) fn of_summaries(&self) -> UserConsent<SummaryWord> {
        let both = self.clone();
        UserConsent(Arc::new(move || both.word().1))
    }
}

impl UserConsent<CaptureWord> {
    pub(crate) fn enabled(&self) -> bool {
        self.word().is_yes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A change at `at_ms`, on a file system that keeps nanoseconds or whole seconds alone.
    fn change(at_ms: i64, keeps_seconds: bool) -> Changed {
        let nanoseconds = at_ms % 1_000 * 1_000_000 + 1;
        Changed::at((at_ms / 1_000, if keeps_seconds { 0 } else { nanoseconds }))
    }

    fn switch_of_a_store() -> (Arc<CaptureSwitch>, Arc<MemoryStore>, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(MemoryStore::open_for_test(dir.path(), "switch"));
        let switch = CaptureSwitch::new(Arc::new(Mutex::new(Some(Arc::clone(&store)))));
        (switch, store, dir)
    }

    fn read_from(word: &CaptureWord) -> ReadFrom {
        match word {
            CaptureWord::Yes { read_from, .. } => *read_from,
            _ => panic!("{word:?}"),
        }
    }

    /// A sitting that no look met: the file said no by one of its keys, a message was said, and the file says yes since. The
    /// change of the file is at 100, and the look at 1,000.
    #[test]
    fn nothing_said_ahead_of_the_files_change_is_read() {
        use std::os::unix::fs::MetadataExt as _;
        for no in [
            r#"{"enabled":false}"#,
            r#"{"memory":{"enabled":false}}"#,
            r#"{"memory":{"auto_promote":false}}"#,
            r#"{"memory":{"auto_capture":false}}"#,
        ] {
            let (switch, _store, _dir) = switch_of_a_store();
            let home = tempfile::tempdir().unwrap();
            let file = home.path().join("eidnara/eidnara.jsonc");
            std::fs::create_dir(file.parent().unwrap()).unwrap();
            let says = || CaptureConsent::default().says(Some(home.path()), None);
            std::fs::write(&file, no).unwrap();
            assert!(matches!(says(), CaptureSetting::No { .. }), "{no}");
            std::fs::write(&file, no.replace("false", "true")).unwrap();
            let stamp = std::fs::metadata(&file).unwrap();
            let start = stamp.ctime() * 1_000 + stamp.ctime_nsec() / 1_000_000 - 100;
            let word = switch.found_at(says(), start + 990, start + 1_000);
            let takes = |at| read_from(&word).takes(Some(start + at));
            assert_eq!([50, 200].map(takes), [false, true], "{no}");
        }
    }

    /// The yes of a file that was last changed then, by a look that ended at `now_ms`.
    fn yes_of(switch: &CaptureSwitch, changed: Changed, now_ms: i64) -> ReadFrom {
        let setting = CaptureSetting::Yes {
            in_jsonc: true,
            changed,
            models: CaptureModels::Any,
        };
        read_from(&switch.found_at(setting, now_ms, now_ms))
    }

    #[test]
    fn what_the_floor_does_not_touch() {
        let (switch, store, _dir) = switch_of_a_store();
        // Without a file there is no change, so each message is read, whatever its time.
        let of_no_file = yes_of(&switch, Changed::NEVER, 1_000);
        for said in [None, Some(i64::MIN), Some(0), Some(1_000)] {
            assert!(of_no_file.takes(said), "{said:?}");
        }
        // The stamp is ahead of the clock, and the clock has yet to catch up with it.
        let ahead = yes_of(&switch, change(5_000, false), 1_000);
        assert_eq!(
            [1_001, 5_020, 5_021].map(|said| ahead.takes(Some(said))),
            [false, false, true]
        );
        // The file was changed, and no no stands in the mark.
        assert!(ahead.takes(None));
        assert_eq!(store.capture_mark().unwrap(), CaptureMark::default());

        // Behind a no that a look met, a message without a time is passed over.
        let no = CaptureSetting::No {
            in_jsonc: true,
            unread: false,
        };
        switch.found_at(no, 6_000, 6_000);
        let behind_a_no = yes_of(&switch, change(7_000, false), 8_000);
        assert_eq!(
            [None, Some(7_020), Some(7_021)].map(|said| behind_a_no.takes(said)),
            [false, false, true]
        );
        // Another change moves the floor and leaves the stored time.
        let edited = yes_of(&switch, change(9_000, false), 10_000);
        assert_eq!(
            [None, Some(7_021), Some(9_021)].map(|said| edited.takes(said)),
            [false, false, true]
        );
        assert_eq!(store.capture_mark().unwrap().on_since_ms, Some(7_020));
    }

    #[test]
    fn a_yes_behind_a_no_counts_from_its_change_or_else_from_the_look() {
        for (off, stood, changed_ms, keeps_seconds, now_ms, on_since) in [
            // Capture was not seen off, so the mark takes no time, and an edit of another key moves none in it.
            (None, None, 60_000, false, 90_000, None),
            (None, Some(50_000), 60_000, false, 90_000, Some(50_000)),
            (Some(50_000), None, 60_000, false, 90_000, Some(60_020)),
            (Some(50_000), None, 60_300, true, 90_000, Some(61_020)),
            // The file is older than the no, by a moment and by an hour.
            (Some(50_000), None, 49_990, false, 90_000, Some(90_000)),
            (Some(50_000), None, 1_000, false, 90_000, Some(90_000)),
            // No message has a time behind the look.
            (Some(50_000), None, 60_300, true, 60_500, Some(60_500)),
            // The clock was set back.
            (Some(50_000), None, 60_000, false, 40_000, Some(50_000)),
            (
                Some(50_000),
                Some(80_000),
                60_000,
                false,
                90_000,
                Some(80_000),
            ),
        ] {
            for (off_by_jsonc, in_jsonc) in [(true, true), (false, false), (false, true)] {
                let mark = CaptureMark {
                    off_ms: off,
                    off_by_jsonc,
                    on_since_ms: stood,
                    ..CaptureMark::default()
                };
                let changed = change(changed_ms, keeps_seconds);
                let behind = behind_a_yes(mark, in_jsonc, changed, now_ms);
                let expected = CaptureMark {
                    on_since_ms: on_since,
                    is_untold: off.is_some(),
                    ..CaptureMark::default()
                };
                assert_eq!(behind, expected, "{mark:?} {changed:?} {now_ms}");
            }
        }
        // The file that says yes was there all the time beside the one that said no.
        let mark = CaptureMark {
            off_ms: Some(50_000),
            off_by_jsonc: true,
            ..CaptureMark::default()
        };
        let behind = behind_a_yes(mark, false, change(60_000, false), 90_000);
        assert_eq!(behind.on_since_ms, Some(90_000));
    }

    /// The numbers of one walk, the same for the same seed.
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, bound: i64) -> i64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            i64::try_from(self.0 % bound.unsigned_abs()).unwrap()
        }
    }

    struct Said {
        at_ms: i64,
        /// Which stretch of the file it was said under.
        under: usize,
        /// Said in a session that was opened with capture off, in a pass that had the file looked at or came within a minute
        /// behind a look that found a no.
        is_shown: bool,
    }

    /// The user turns capture off and on, edits other keys, takes the file away, and says something in between, in two
    /// sessions: one that offers what it said, so that a look follows, and one that was opened with capture off, whose passes have the file
    /// looked at where they are due. The daemon looks, meets a file that does not answer or that is changed while the look
    /// lasts, and starts anew, and the clock is set forward and back. A harness offers all that was said again and again,
    /// as a fork does. Whatever the order:
    ///
    /// - what was said while the file said no is never read, where a look met that stretch or a pass showed the message. Where
    ///   the yes bears a stamp and the clock was not set back, it is not read either where no look met the no;
    /// - what was said while it said yes is passed over only where the file was changed behind it, by what its stamp shows,
    ///   where the change bears no later time than the no ahead of it, or where the clock was set back.
    ///
    /// The clock goes back behind a look alone. A message of the time between the last look and that step has a time that
    /// nothing here can tell from a later one.
    #[test]
    fn no_order_of_events_reads_what_was_said_under_a_no_that_was_met() {
        let mut read = 0;
        let mut passed_over = 0;
        for seed in 1..=20 {
            let dir = tempfile::tempdir().unwrap();
            let store = Arc::new(MemoryStore::open_for_test(dir.path(), "switch"));
            let slot = Arc::new(Mutex::new(Some(store)));
            let mut switch = CaptureSwitch::new(Arc::clone(&slot));
            let mut dice = Dice(0x9e37_79b9_7f4a_7c15_u64.wrapping_mul(seed));
            let mut clock = 1_800_000_000_000;
            let keeps_seconds = seed % 3 == 0;
            // The clock is set back in every other walk alone.
            let mut went_back = false;
            // Whether each stretch of the file says yes, and whether a look met it.
            let mut stretches = vec![(true, false)];
            let mut changed = change(clock - 60_000, keeps_seconds);
            // The last no that no yes has followed, and up to when a yes that was no later than one was passed over.
            let (mut last_no, mut undated_to) = (None, i64::MIN);
            let mut was_off = false;
            let mut said: Vec<Said> = Vec::new();
            for step in 0..400 {
                clock += [0, 1, 7, 400, 90_000][usize::try_from(dice.below(5)).unwrap()];
                let now = stretches.len() - 1;
                let says_yes = stretches[now].0;
                // What a look reads that begins now.
                let (began, reads) = (clock, changed);
                let (mut looks, mut goes_back) = (true, false);
                match dice.below(14) {
                    0..=2 => {
                        said.push(Said {
                            at_ms: clock,
                            under: now,
                            is_shown: false,
                        });
                        looks = false;
                    }
                    3 | 4 => {
                        let is_due = switch.is_due_at(clock);
                        let answers = dice.below(4) > 0;
                        said.push(Said {
                            at_ms: clock,
                            under: now,
                            is_shown: !is_due || answers,
                        });
                        looks = is_due && answers;
                    }
                    event @ 5..=7 => {
                        // An edit of another key leaves the word as it is.
                        let will_say_yes = says_yes != (event != 7);
                        stretches.push((will_say_yes, false));
                        changed = change(clock - dice.below(11), keeps_seconds);
                        // Or the file is taken away, which is a yes that no stamp dates.
                        if will_say_yes && dice.below(4) == 0 {
                            changed = Changed::NEVER;
                        }
                        looks = false;
                    }
                    8 => {
                        switch = CaptureSwitch::new(Arc::clone(&slot));
                        looks = false;
                    }
                    9 => {
                        // The file is changed behind its reading, and the look ends later, but in time.
                        clock += 700;
                        stretches.push((says_yes != (dice.below(2) == 0), false));
                        changed = change(clock - dice.below(11), keeps_seconds);
                        said.push(Said {
                            at_ms: clock + 500,
                            under: now + 1,
                            is_shown: false,
                        });
                        clock += 1_000;
                    }
                    10 => goes_back = seed % 2 == 0 && dice.below(4) == 0,
                    _ => {}
                }
                if !looks {
                    continue;
                }
                stretches[now].1 = true;
                let setting = match says_yes {
                    true => CaptureSetting::Yes {
                        in_jsonc: true,
                        changed: reads,
                        models: CaptureModels::Any,
                    },
                    false => CaptureSetting::No {
                        in_jsonc: true,
                        unread: false,
                    },
                };
                let word = switch.found_at(setting, began, clock);
                assert_eq!(word.is_yes(), says_yes);
                if let CaptureWord::Yes { read_from, .. } = word {
                    if last_no.take().is_some_and(|no| reads.stamped_ms <= no) {
                        undated_to = undated_to.max(clock);
                    }
                    let latest = stretches.len() - 1;
                    for message in &said {
                        let (was_yes, was_met) = stretches[message.under];
                        let takes = read_from.takes(Some(message.at_ms));
                        let case = format!("seed {seed}, step {step}, said at {}", message.at_ms);
                        assert!(
                            was_yes || !takes || !(was_met || message.is_shown),
                            "read under a no: {case}"
                        );
                        // A stretch behind `now` began behind this look's reading, so a later look judges it.
                        let is_judged =
                            !went_back && reads != Changed::NEVER && message.under <= now;
                        assert!(
                            was_yes || !takes || !is_judged,
                            "read under a no that nothing met: {case}"
                        );
                        let may_pass_over = message.at_ms <= reads.over_by_ms
                            || was_off
                                && (message.under < latest
                                    || message.at_ms <= changed.over_by_ms.max(undated_to)
                                    || went_back);
                        assert!(!was_yes || takes || may_pass_over, "lost: {case}");
                        read += usize::from(takes);
                        passed_over += usize::from(!takes);
                    }
                } else {
                    was_off = true;
                    last_no = last_no.max(Some(began));
                }
                if goes_back {
                    clock -= dice.below(3_600_000);
                    went_back = true;
                }
            }
        }
        assert!(read > 1_000 && passed_over > 1_000, "{read} {passed_over}");
    }
}
