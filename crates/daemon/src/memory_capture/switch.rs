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
//! by the clock of another host moves the time of the file's change by the difference, and the time that stands as far as
//! the last no and the end of the look let it.

use std::ffi::OsString;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use memory_store::{CaptureMark, MemoryStore};
use serde_json::json;

use super::{USER_FILE_ANSWERS, UserConsent, look_time};
use crate::config::{
    CaptureConsent, CaptureModels, CaptureSetting, Changed, SessionKeys, SummaryWord,
};
use crate::dispatch::PreparedOutcome;
use crate::kernel_routes::STORE_JOBS;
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

/// Which messages are read: those said later than both times. Two looks at one file and one mark give equal values, by which
/// the session review tells that nothing changed since it chose its messages. So no value here is of the look itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadFrom {
    /// When capture came on again behind a no, by the mark. Absent where capture was never seen off.
    since_ms: Option<i64>,
    /// By when the last change of the user's file was over. Absent where nothing shows a change. It is not cut to the end of
    /// the look, also where it is ahead of the clock: a cut one lets through what was said under a no where the clock was set
    /// back behind the change.
    changed_ms: Option<i64>,
    is_untold: bool,
    /// From when on this daemon has seen the file say yes as it stands, by the kernel's boot clock in milliseconds
    /// ([`CaptureSwitch::sight_of`]). Each later look at the unchanged file gives the same value. Absent until a second
    /// look has settled it.
    seen_boot_ms: Option<i64>,
}

/// The kernel's boot clock in milliseconds. Every process of one boot reads the same line, and neither `date -s`,
/// a time server nor a resume from sleep moves a reading against another.
pub(crate) fn boot_clock_ms() -> i64 {
    let now = rustix::time::clock_gettime(rustix::time::ClockId::Boottime);
    now.tv_sec
        .saturating_mul(1_000)
        .saturating_add(now.tv_nsec / 1_000_000)
}

/// The id of this boot, which names whose boot clock a reading is of. `None` where the kernel gives none.
pub(crate) fn boot_id() -> Option<&'static str> {
    static BOOT: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    BOOT.get_or_init(|| {
        let id = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
        let id = id.trim();
        (!id.is_empty()).then(|| id.to_owned())
    })
    .as_deref()
}

impl ReadFrom {
    /// Whether a message said at `said_at_ms` is read. One whose harness gives no time is not where capture was seen off.
    pub(crate) fn takes(self, said_at_ms: Option<i64>) -> bool {
        match said_at_ms {
            Some(said) => self.since_ms.max(self.changed_ms) < Some(said),
            None => self.since_ms.is_none(),
        }
    }

    /// [`Self::takes`], and a message that its harness saw typed at `typed_boot_ms` of this boot's boot clock, later
    /// than this daemon first saw the file say yes as it stands now. No clock that can be set is read for that. The file
    /// has not changed since that look, or its stamp would be another, so the message was typed under its yes, whatever
    /// its time and the file's say behind a clock that was set back or a harness whose clock stands behind. The two
    /// readings are of one clock, so they need no margin: a later millisecond is a later instant. The answer has to be
    /// of a look that began behind the message's arrival, as a hand-in's is: one kept from an earlier look would read
    /// what was typed under a no that came between.
    pub(crate) fn takes_typed(self, said_at_ms: Option<i64>, typed_boot_ms: Option<i64>) -> bool {
        self.takes(said_at_ms) || self.saw_typed(typed_boot_ms, boot_clock_ms())
    }

    /// Whether `typed_boot_ms` is later than the sight of the yes and not ahead of `now_boot_ms`.
    fn saw_typed(self, typed_boot_ms: Option<i64>, now_boot_ms: i64) -> bool {
        matches!((self.seen_boot_ms, typed_boot_ms), (Some(seen), Some(typed)) if seen < typed && typed <= now_boot_ms)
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
    /// A mark that the store did not take. Its times count beside those of the stored one.
    unsaved: Mutex<Option<CaptureMark>>,
    /// When the last look began, where it found a no, and else a time that never was.
    last_no_ms: AtomicI64,
    /// Whether a look runs that a pass has started.
    is_looking: AtomicBool,
    /// The yes that the looks of this process have seen last. None behind a no.
    sight: Mutex<Option<Sight>>,
}

/// A yes of the file as looks of this process saw it: by the change of the file that says it and by which file that is.
struct Sight {
    changed: Changed,
    in_jsonc: bool,
    /// The boot-clock time at the end of the first look that saw it.
    first_ms: i64,
    /// The boot-clock time at the end of the first look that saw it again once no other change could bear its stamp.
    settled_ms: Option<i64>,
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
            sight: Mutex::default(),
        })
    }

    /// From when on the file has said the yes whose last change is `changed`, by a look that ends at `now_boot_ms` of
    /// the boot clock: the end of the first look that saw this change again once no other one could bear its stamp.
    ///
    /// A file system stamps by a clock that stands up to 20 ms behind, and by whole seconds on some, so two changes
    /// that close together bear one stamp, and a no between two looks at that stamp would go unseen. A change later than
    /// that bears another stamp. So the first look at a stamp settles nothing, and the first one that ends as far behind
    /// it as a stamp can lie behind its change ([`Changed::at`]) settles the sight for as long as the stamp stands.
    fn sight_of(&self, changed: Changed, in_jsonc: bool, now_boot_ms: i64) -> Option<i64> {
        let mut sight = self.sight.lock().unwrap_or_else(PoisonError::into_inner);
        match sight.as_mut() {
            Some(seen) if seen.changed == changed && seen.in_jsonc == in_jsonc => {
                let slack_ms = changed.over_by_ms.saturating_sub(changed.stamped_ms);
                if seen.settled_ms.is_none()
                    && seen.first_ms.saturating_add(slack_ms) <= now_boot_ms
                {
                    seen.settled_ms = Some(now_boot_ms);
                }
                seen.settled_ms
            }
            _ => {
                *sight = Some(Sight {
                    changed,
                    in_jsonc,
                    first_ms: now_boot_ms,
                    settled_ms: None,
                });
                None
            }
        }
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

    /// Looks at the file by `says`, takes in what it found, and answers what capture may do. A look that gives no setting, or
    /// whose file took [`USER_FILE_ANSWERS`] or longer, changes nothing, whatever it read. One that began late, for whoever had waited behind
    /// another, can still change the mark when he has given up.
    pub(crate) fn look(&self, says: impl FnOnce() -> Option<CaptureSetting>) -> CaptureWord {
        let (began, began_ms) = (look_time(), now_ms());
        let setting = says().filter(|_| look_time().duration_since(began) < USER_FILE_ANSWERS);
        let Some(setting) = setting else {
            return CaptureWord::Unanswered;
        };
        self.found_at(setting, began_ms, now_ms())
    }

    /// [`Self::found_at_by`] for a look that ends now by the boot clock.
    fn found_at(&self, setting: CaptureSetting, began_ms: i64, now_ms: i64) -> CaptureWord {
        self.found_at_by(setting, began_ms, now_ms, boot_clock_ms())
    }

    /// A look can last, and the user can change the file behind its reading. So a no counts from when the look began, and
    /// a change that came behind it is a later one.
    fn found_at_by(
        &self,
        setting: CaptureSetting,
        began_ms: i64,
        now_ms: i64,
        now_boot_ms: i64,
    ) -> CaptureWord {
        let last_no = match setting {
            CaptureSetting::No { .. } => began_ms,
            CaptureSetting::Yes { .. } => i64::MIN,
        };
        self.last_no_ms.store(last_no, Ordering::Release);
        if matches!(setting, CaptureSetting::No { .. }) {
            *self.sight.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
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
                    seen_boot_ms: self.sight_of(changed, in_jsonc, now_boot_ms),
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

    /// Changes the mark by `change`, which is given what stands: a mark that the store did not take goes with the stored one,
    /// and no time of either goes back. A yes counts once the store holds its mark. Any other answer takes nothing, so it is
    /// given at once, and the next change brings its mark to the store. Nothing is written over a mark that does not read.
    /// The store is held as a store job, so a stop of the daemon waits for it.
    fn take_in(
        &self,
        change: impl FnOnce(Result<CaptureMark, String>) -> Result<(CaptureMark, CaptureWord), String>,
    ) -> CaptureWord {
        let mut unsaved = self.unsaved.lock().unwrap_or_else(PoisonError::into_inner);
        let _job = STORE_JOBS.token();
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
        let stands = match (*unsaved, &stored) {
            (Some(kept), Ok(stored)) => Ok(CaptureMark {
                off_ms: kept.off_ms.max(stored.off_ms),
                on_since_ms: kept.on_since_ms.max(stored.on_since_ms),
                ..kept
            }),
            (Some(kept), Err(_)) => Ok(kept),
            (None, stored) => stored.clone(),
        };
        let (mark, word) = match change(stands) {
            Ok(changed) => changed,
            Err(error) => return failed(error),
        };
        if stored.as_ref() == Ok(&mark) {
            *unsaved = None;
            return word;
        }
        match stored.and_then(|_| open()).and_then(|store| {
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
    use std::time::Instant;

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
    /// change of the file is at 100, and the look at 3,000. The message behind the change comes behind the second more of a
    /// file system that keeps whole seconds alone. The file bears either of its two names.
    #[test]
    fn nothing_said_ahead_of_the_files_change_is_read() {
        use std::os::unix::fs::MetadataExt as _;
        let nos = [
            r#"{"enabled":false}"#,
            r#"{"memory":{"enabled":false}}"#,
            r#"{"memory":{"auto_promote":false}}"#,
            r#"{"memory":{"auto_capture":false}}"#,
        ];
        let names = ["eidnara.jsonc", "eidnara.json"];
        for (no, name) in nos.into_iter().flat_map(|no| names.map(|name| (no, name))) {
            let (switch, _store, _dir) = switch_of_a_store();
            let home = tempfile::tempdir().unwrap();
            let file = home.path().join("eidnara").join(name);
            std::fs::create_dir(file.parent().unwrap()).unwrap();
            let says = || {
                CaptureConsent::default()
                    .says(Some(home.path()), None)
                    .unwrap()
            };
            std::fs::write(&file, no).unwrap();
            assert!(matches!(says(), CaptureSetting::No { .. }), "{no} {name}");
            std::fs::write(&file, no.replace("false", "true")).unwrap();
            let stamp = std::fs::metadata(&file).unwrap();
            let start = stamp.ctime() * 1_000 + stamp.ctime_nsec() / 1_000_000 - 100;
            let word = switch.found_at(says(), start + 2_990, start + 3_000);
            let takes = |at| read_from(&word).takes(Some(start + at));
            assert_eq!([50, 2_000].map(takes), [false, true], "{no} {name}");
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

    /// Behind a no that nothing met, the clock was set back ahead of the user's yes. What was said in between bears a later
    /// time than the change of the file, so it can be read. Where a look met the no, that holds up to the time of the look.
    #[test]
    fn a_clock_set_back_ahead_of_the_yes_opens_what_was_said_later_by_it() {
        let (switch, _store, _dir) = switch_of_a_store();
        let changed = change(60_000, false);
        assert!(yes_of(&switch, changed, 61_000).takes(Some(90_001)));
        let no = CaptureSetting::No {
            in_jsonc: true,
            unread: false,
        };
        switch.found_at(no, 90_000, 90_000);
        let behind = yes_of(&switch, changed, 61_000);
        let takes = [90_000, 90_001].map(|said| behind.takes(Some(said)));
        assert_eq!(takes, [false, true]);
    }

    /// A look meets a no while nobody can read the mark: the store is not open yet, or its row is damaged. The no counts once
    /// the mark reads, and neither the settled time that stood there nor the last no goes back, also where the clock was set
    /// back meanwhile.
    #[test]
    fn a_no_behind_a_mark_that_does_not_read_takes_no_settled_time_back() {
        let no = CaptureSetting::No {
            in_jsonc: true,
            unread: false,
        };
        let settled = CaptureMark {
            on_since_ms: Some(5_000),
            ..CaptureMark::default()
        };
        for (is_damaged, off_ms, on_since_ms) in [
            (false, None, Some(5_000)),
            (false, Some(5_000), Some(3_000)),
            (true, None, Some(5_000)),
        ] {
            let stood = CaptureMark {
                off_ms,
                on_since_ms,
                ..CaptureMark::default()
            };
            let dir = tempfile::tempdir().unwrap();
            let store = Arc::new(MemoryStore::open_for_test(dir.path(), "switch"));
            store.keep_capture_mark(stood).unwrap();
            let turn = |from: &str, to: &str| {
                let (from, to) = (
                    format!("\"on_since_ms\":{from}"),
                    format!("\"on_since_ms\":{to}"),
                );
                let sql = format!("UPDATE cache_state SET meta=replace(meta,'{from}','{to}')");
                store.execute_tag_sql_for_test(&sql).unwrap();
            };
            let slot = Arc::new(Mutex::new(is_damaged.then(|| Arc::clone(&store))));
            let switch = CaptureSwitch::new(Arc::clone(&slot));
            if is_damaged {
                turn("5000", "\"x\"");
            }
            let word = switch.found_at(no.clone(), 1_000, 1_000);
            assert_eq!(word, CaptureWord::No { unread: false });
            if is_damaged {
                assert!(store.capture_mark().is_err(), "nothing is written over it");
                turn("\"x\"", "5000");
            }
            *slot.lock().unwrap() = Some(Arc::clone(&store));
            let behind = yes_of(&switch, change(1_500, false), 2_000);
            let takes = [5_000, 5_001].map(|said| behind.takes(Some(said)));
            assert_eq!(takes, [false, true], "{is_damaged}");
            // The no was met, so the user is told.
            let expected = CaptureMark {
                is_untold: true,
                ..settled
            };
            assert_eq!(store.capture_mark().unwrap(), expected, "{is_damaged}");
        }
    }

    /// Another call holds the store as a look brings its no there. The look is a store job, so the store jobs are not over
    /// until the no is in the store. A stop waits for them.
    #[tokio::test]
    async fn a_look_holds_the_store_as_a_store_job() {
        use crate::kernel_routes::store_jobs_ended;
        let (switch, store, _dir) = switch_of_a_store();
        let (holds, held) = std::sync::mpsc::channel();
        let (lets_go, let_go) = std::sync::mpsc::channel::<()>();
        let of_the_other = Arc::clone(&store);
        let other = std::thread::spawn(move || {
            let hold = of_the_other.with_conn_for_test(|_| {
                holds.send(()).unwrap();
                let _ = let_go.recv();
                Ok(())
            });
            hold.unwrap();
        });
        held.recv().unwrap();
        let no = CaptureSetting::No {
            in_jsonc: true,
            unread: false,
        };
        let look = std::thread::spawn(move || switch.found_at(no, 1_000, 1_000));
        let until = Instant::now() + Duration::from_secs(10);
        while STORE_JOBS.is_empty() {
            assert!(Instant::now() < until, "the look is no store job");
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        let ended = tokio::time::timeout(Duration::from_millis(100), store_jobs_ended()).await;
        assert!(ended.is_err(), "the look still waits for the store");
        lets_go.send(()).unwrap();
        let ended = tokio::time::timeout(Duration::from_secs(20), store_jobs_ended()).await;
        ended.expect("the jobs end once the look has");
        assert_eq!(store.capture_mark().unwrap().off_ms, Some(1_000));
        look.join().unwrap();
        other.join().unwrap();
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
        /// When it was typed, by the boot clock, which goes on where the wall clock is set back.
        boot_ms: i64,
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
    ///
    /// The boot clock goes on through every step of the wall clock, and each message bears its reading. By it alone
    /// ([`ReadFrom::saw_typed`]), and at a look that began behind the message, as a hand-in's does, nothing said while the
    /// file said no is read: where a look met the no or a pass showed the message, and where the yes bears a stamp, also
    /// where the wall clock was set back. It reads what the two dates pass over behind a clock that went back.
    #[test]
    fn no_order_of_events_reads_what_was_said_under_a_no_that_was_met() {
        let mut read = 0;
        let mut passed_over = 0;
        let (mut by_floor, mut by_mark) = (0, 0);
        let (mut by_sight, mut by_sight_alone) = (0, 0);
        for seed in 1..=20 {
            let dir = tempfile::tempdir().unwrap();
            let store = Arc::new(MemoryStore::open_for_test(dir.path(), "switch"));
            let slot = Arc::new(Mutex::new(Some(store)));
            let mut switch = CaptureSwitch::new(Arc::clone(&slot));
            let mut dice = Dice(0x9e37_79b9_7f4a_7c15_u64.wrapping_mul(seed));
            let mut clock = 1_800_000_000_000;
            let mut boot = 1_000_000;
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
                let passed = [0, 1, 7, 400, 90_000][usize::try_from(dice.below(5)).unwrap()];
                clock += passed;
                boot += passed;
                let began_boot = boot;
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
                            boot_ms: boot,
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
                            boot_ms: boot,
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
                        boot += 700;
                        stretches.push((says_yes != (dice.below(2) == 0), false));
                        changed = change(clock - dice.below(11), keeps_seconds);
                        said.push(Said {
                            at_ms: clock + 500,
                            under: now + 1,
                            is_shown: false,
                            boot_ms: boot + 500,
                        });
                        clock += 1_000;
                        boot += 1_000;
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
                let word = switch.found_at_by(setting, began, clock, boot);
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
                        assert!(
                            !takes || message.at_ms > reads.over_by_ms,
                            "read ahead of the file's change: {case}"
                        );
                        by_floor += usize::from(!was_yes && !was_met && is_judged);
                        by_mark += usize::from(!was_yes && was_met && reads == Changed::NEVER);
                        let may_pass_over = message.at_ms <= reads.over_by_ms
                            || was_off
                                && (message.under < latest
                                    || message.at_ms <= changed.over_by_ms.max(undated_to)
                                    || went_back);
                        assert!(!was_yes || takes || may_pass_over, "lost: {case}");
                        read += usize::from(takes);
                        passed_over += usize::from(!takes);
                        // By the boot clock alone, for a look that began behind the message.
                        let saw = message.boot_ms <= began_boot
                            && read_from.saw_typed(Some(message.boot_ms), boot);
                        assert!(
                            was_yes || !saw || !(was_met || message.is_shown),
                            "seen typed under a no: {case}"
                        );
                        let is_judged_by_sight = reads != Changed::NEVER && message.under <= now;
                        assert!(
                            was_yes || !saw || !is_judged_by_sight,
                            "seen typed under a no that nothing met: {case}"
                        );
                        by_sight += usize::from(saw);
                        by_sight_alone += usize::from(saw && !takes);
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
        assert!(by_floor > 100 && by_mark > 100, "{by_floor} {by_mark}");
        eprintln!("seen typed: {by_sight}, of them passed over by the dates: {by_sight_alone}");
        assert!(
            by_sight > 0 && by_sight_alone > 0,
            "{by_sight} {by_sight_alone}"
        );
    }

    /// The file was last changed at 5,000 of the wall clock, and this daemon first saw its yes five seconds ago by the
    /// boot clock. A message whose own time is a day behind the file's is passed over by the two stamps. It is read
    /// where its harness saw it typed, by the boot clock, later than that first sight and not ahead of now: 2,000 ms
    /// ago is, the sight's own millisecond and the one before it are not, a minute ahead of the clock is not, and a
    /// message with no such time is not.
    #[test]
    fn a_message_seen_typed_behind_the_first_sight_of_the_yes_is_read_whatever_its_stamp_says() {
        let now = boot_clock_ms();
        let read_from = ReadFrom {
            since_ms: None,
            changed_ms: Some(5_000),
            is_untold: false,
            seen_boot_ms: Some(now - 5_000),
        };
        let a_day_behind = Some(5_000 - 86_400_000);
        assert!(!read_from.takes(a_day_behind));
        let typed = [now - 2_000, now - 5_000, now - 5_001, now + 60_000];
        assert_eq!(
            typed.map(|typed| read_from.takes_typed(a_day_behind, Some(typed))),
            [true, false, false, false]
        );
        assert!(!read_from.takes_typed(a_day_behind, None));
        // What the two stamps read is read with or without the harness's sight of it.
        assert!(read_from.takes_typed(Some(5_001), None));
        // A sight that no second look has settled reads nothing.
        let unsettled = ReadFrom {
            seen_boot_ms: None,
            ..read_from
        };
        assert!(!unsettled.takes_typed(a_day_behind, Some(now - 2_000)));
    }

    /// The sight of a yes is settled by the first look that ends as far behind the first look at its stamp as a stamp can
    /// lie behind its change: 20 ms, or 1,020 ms for a stamp of whole seconds. The first look at a stamp settles
    /// nothing, the settled sight stands for every later look at the unchanged file, and a change of the file and a no
    /// each begin anew.
    #[test]
    fn a_second_look_settles_the_sight_once_no_other_change_can_bear_the_stamp() {
        let (switch, _store, _dir) = switch_of_a_store();
        let seen = |changed: Changed, boot_ms: i64| {
            let setting = CaptureSetting::Yes {
                in_jsonc: true,
                changed,
                models: CaptureModels::Any,
            };
            read_from(&switch.found_at_by(setting, 20_000, 20_000, boot_ms)).seen_boot_ms
        };
        let by_nanoseconds = change(5_000, false);
        assert_eq!(
            [100, 119, 120, 500].map(|boot_ms| seen(by_nanoseconds, boot_ms)),
            [None, None, Some(120), Some(120)]
        );
        let by_seconds = change(8_000, true);
        assert_eq!(
            [600, 1_619, 1_620, 9_000].map(|boot_ms| seen(by_seconds, boot_ms)),
            [None, None, Some(1_620), Some(1_620)]
        );
        let no = CaptureSetting::No {
            in_jsonc: true,
            unread: false,
        };
        switch.found_at_by(no, 21_000, 21_000, 9_500);
        assert_eq!(
            [9_600, 10_620].map(|boot_ms| seen(by_seconds, boot_ms)),
            [None, Some(10_620)]
        );
    }

    /// Capture is turned off and on again within the 20 ms that a stamp can lie behind its change, so the file bears the
    /// stamp of the yes that the first look saw, and no look met the no. A line typed in between, at 105 of the boot
    /// clock, is not read by the sight: neither at the look of 110, which settles nothing, nor at the look of 130, whose
    /// sight begins at 130. A line typed at 131 is. A switch whose first look settled the sight at 100 would read the
    /// line of 105.
    #[test]
    fn a_no_within_the_stamp_of_the_yes_ahead_of_it_is_not_read_by_the_sight() {
        let (switch, _store, _dir) = switch_of_a_store();
        let stamp = change(5_000, false);
        let looked = |boot_ms: i64| {
            let setting = CaptureSetting::Yes {
                in_jsonc: true,
                changed: stamp,
                models: CaptureModels::Any,
            };
            read_from(&switch.found_at_by(setting, 20_000, 20_000, boot_ms))
        };
        assert!(!looked(100).saw_typed(Some(105), 110));
        assert!(!looked(110).saw_typed(Some(105), 110));
        let settled = looked(130);
        assert_eq!(settled.seen_boot_ms, Some(130));
        assert!(!settled.saw_typed(Some(105), 140));
        assert!(settled.saw_typed(Some(131), 140));
    }

    /// The harness's boot-clock time counts where it names this daemon's boot, and under another boot's id or none it
    /// is a reading of a clock that this daemon does not have.
    #[test]
    fn a_boot_clock_time_of_another_boot_is_left_out() {
        let offered = |boot: Option<&str>| {
            let mut message = json!({"id":"m","role":"user","text":"t","typed_boot_ms":7});
            if let Some(boot) = boot {
                message["boot_id"] = json!(boot);
            }
            let message: super::super::OfferedMessage = serde_json::from_value(message).unwrap();
            message.split().1.typed_boot_ms
        };
        let this_boot = boot_id().expect("the kernel names its boot");
        assert_eq!(offered(Some(this_boot)), Some(7));
        assert_eq!(offered(Some("00000000-0000-0000-0000-000000000000")), None);
        assert_eq!(offered(None), None);
    }
}
