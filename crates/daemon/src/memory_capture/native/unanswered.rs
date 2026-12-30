//! What an extraction that got no answer says of its sources.
//!
//! Such an end is no failure of a source: a model was too slow for the request, the provider refused it for a reason
//! that it did not name, or nobody could be reached. So the store records none, and none of the nine that end a source
//! is spent. But the same request can get no answer ever, and one source can keep each other one beside it from its
//! answer. So such an end moves the stage of a source as a recorded failure does: behind the first it goes alone and to
//! the next model of the chain, behind the second without the stored rows, and the third lets it rest for as long as a
//! pause. The others have their turn meanwhile. A harness ends its run at the first request without an answer, so a
//! dozen such sources at the head would use up its requests: behind its third rest, which is where nine recorded failures
//! would have ended it, a source goes behind the others.
//!
//! Where nobody was reached the ends say nothing of the source. As long as no other source of the queue was answered
//! since its first such end, or since the start of the daemon, that cannot be told. So such a rest is half an hour at
//! first and twice as long each time, up to a pause, and the next answer for another source ends it.
//!
//! All of it lives in memory, and a start of the daemon ends the rests as it ends the pauses. A daemon can live for a few
//! turns alone, as where the machine is switched off each night. So behind a start what the store holds of a source stands
//! in for its ends: its dispatches, its recorded failures and the word of its last end ([`Unanswered::recall`]).

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use memory_store::memory_capture::{
    CAPTURE_FAILURE_PAUSE_MS, CaptureJob, MAX_CAPTURE_FAILURES, RipeSource,
};

/// The sources that are held at most.
const MAX_SOURCES: usize = 1024;
/// The queues of which an answer is held at most. In one that is let go of, a source that is recalled rests for a short
/// time first. Each session of an observational queue counts as a queue here.
const MAX_ANSWERED_QUEUES: usize = 1024;
/// A job's id is a SHA-256 digest in hex.
const JOB_ID_BYTES: usize = 64;

/// The first rest of a source where nobody was answered beside it.
const FIRST_DOUBTFUL_REST_MS: i64 = 30 * 60 * 1000;
/// The doublings that bring it past a pause.
const MOST_DOUBLINGS: u32 = 4;
const _: () = assert!(FIRST_DOUBTFUL_REST_MS << MOST_DOUBLINGS >= CAPTURE_FAILURE_PAUSE_MS);

/// The rests with which a source keeps its place among the others.
const RESTS_IN_PLACE: u32 = 2;

/// A node of a tree is half full at the least.
pub(crate) const RETAINED_BYTES_BOUND: u64 =
    (MAX_SOURCES * (3 * size_of::<(i64, Source)>() + JOB_ID_BYTES)
        + MAX_ANSWERED_QUEUES * 3 * size_of::<u64>()) as u64;

#[derive(Default)]
struct Source {
    queue: u64,
    /// By a hash, to let go of it with its session.
    session: u64,
    job_id: String,
    /// Its ends without an answer, counted round to the next rest.
    ends: u32,
    /// Another source of the queue was answered since the first of them, or since the start behind which it was recalled.
    another_was_answered: bool,
    /// Its rests while none was: an outage can have brought them, and the first answer takes them back.
    doubtful_rests: u32,
    /// When its last rest ends.
    rests_until_ms: i64,
    /// The end of a rest that an answer has ended and the store has not, or that was over by the clock of that answer: the
    /// store holds it on, and it stands ahead again of a clock that is set back. The next answer asks the store again.
    owed_until_ms: i64,
    /// Its other rests.
    rests: u32,
}

/// A rest that ends ahead of its time `until_ms`, which is what the store holds of it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct EndedRest {
    pub(super) rowid: i64,
    pub(super) job_id: String,
    pub(super) until_ms: i64,
}

fn key_of(session_id: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    session_id.hash(&mut hasher);
    hasher.finish()
}

#[derive(Default)]
pub(super) struct Unanswered {
    /// By row, which a later source can be given once this one is deleted.
    sources: BTreeMap<i64, Source>,
    /// The queues in which a source was answered since the start of the daemon, and on an observational route the
    /// sessions of them.
    answered: BTreeSet<u64>,
    /// Seat h307's prototype: by queue, when one of its resting sources was last let through as a probe.
    probed: BTreeMap<u64, i64>,
}

impl Source {
    fn of(queue: u64, job: &CaptureJob) -> Self {
        Self {
            queue,
            session: key_of(&job.session_id),
            job_id: job.job_id.clone(),
            ..Self::default()
        }
    }

    fn goes_behind(&self) -> bool {
        self.rests.saturating_add(self.doubtful_rests) > RESTS_IN_PLACE
    }
}

/// The rests that a source has had, as far as the store tells. It holds how many dispatches and how many recorded failures
/// there were, and not their order. So each third dispatch stands for a rest, recorded failures among the three, but for
/// those that brought a pause of the store's own, and a source can go behind the others sooner than it did ahead of the
/// start.
fn rests_by_the_store(attempts: u32, failures: u32) -> u32 {
    (attempts / MAX_CAPTURE_FAILURES).saturating_sub(failures / MAX_CAPTURE_FAILURES)
}

impl Unanswered {
    /// Whether nothing is held of `job`, though it was dispatched for more than its recorded failures.
    pub(super) fn has_forgotten(&self, job: &CaptureJob) -> bool {
        let source = self.sources.get(&job.rowid);
        job.attempts > job.failures && source.is_none_or(|source| source.job_id != job.job_id)
    }

    /// Notes for those of `jobs` in the rows `got_no_answer`, whose last extraction got no answer and of which nothing is
    /// held, the ends that an earlier daemon had noted: their dispatches but for those of their recorded failures. One that
    /// its harness cancelled counts among them, since the store tells it from no other. They count as the source's own, and
    /// no answer gives it back its place: the first answer behind each start would else bring every refused source to the
    /// head again. An outage can go on behind the start, so another one was answered beside it where that was since the
    /// start.
    ///
    /// None of `jobs` gives its place to another one of them.
    pub(super) fn recall(
        &mut self,
        queue: u64,
        jobs: &[CaptureJob],
        got_no_answer: &[i64],
        now_ms: i64,
    ) {
        for job in jobs {
            if !got_no_answer.contains(&job.rowid) {
                continue;
            }
            let source = Source {
                ends: job.attempts.saturating_sub(job.failures) % MAX_CAPTURE_FAILURES,
                another_was_answered: self.answered.contains(&queue),
                rests: rests_by_the_store(job.attempts, job.failures),
                ..Source::of(queue, job)
            };
            self.sources.insert(job.rowid, source);
        }
        self.keep_to_the_bound(jobs, now_ms);
    }

    /// The failure stage of `job`: its recorded failures since its pause and its ends without an answer.
    pub(super) fn stage(&self, job: &CaptureJob) -> u32 {
        let source = self.sources.get(&job.rowid);
        let source = source.filter(|source| source.job_id == job.job_id);
        (job.failures + source.map_or(0, |source| source.ends)) % MAX_CAPTURE_FAILURES
    }

    /// Whether `job` goes behind the other sources.
    pub(super) fn goes_behind(&self, job: &CaptureJob) -> bool {
        let source = self.sources.get(&job.rowid);
        source.is_some_and(|source| source.job_id == job.job_id && source.goes_behind())
    }

    /// Whether `ripe` goes behind the other sources, now or once it is recalled. It is not recalled for the question.
    pub(super) fn would_go_behind(&self, ripe: &RipeSource) -> bool {
        match self.sources.get(&ripe.rowid) {
            Some(source) if source.job_id == ripe.job_id => source.goes_behind(),
            _ => {
                ripe.got_no_answer
                    && ripe.attempts > ripe.failures
                    && rests_by_the_store(ripe.attempts, ripe.failures) > RESTS_IN_PLACE
            }
        }
    }

    /// An extraction of `jobs` got no answer. Returns those of them that rest now, and until when.
    pub(super) fn note_silence<'a>(
        &mut self,
        queue: u64,
        jobs: &'a [CaptureJob],
        now_ms: i64,
    ) -> Vec<(&'a CaptureJob, i64)> {
        let mut resting = Vec::new();
        for job in jobs {
            let source = self.sources.entry(job.rowid).or_default();
            if source.job_id != job.job_id {
                *source = Source::of(queue, job);
            }
            source.ends = (source.ends + 1) % MAX_CAPTURE_FAILURES;
            let rests = (job.failures + source.ends).is_multiple_of(MAX_CAPTURE_FAILURES);
            if !rests {
                continue;
            }
            let mut rest_ms = CAPTURE_FAILURE_PAUSE_MS;
            if source.another_was_answered {
                source.rests = source.rests.saturating_add(1);
            } else {
                let doublings = source.doubtful_rests.min(MOST_DOUBLINGS);
                rest_ms = rest_ms.min(FIRST_DOUBTFUL_REST_MS << doublings);
                source.doubtful_rests = source.doubtful_rests.saturating_add(1);
            }
            source.rests_until_ms = now_ms.saturating_add(rest_ms);
            source.owed_until_ms = 0;
            resting.push((job, source.rests_until_ms));
        }
        self.keep_to_the_bound(jobs, now_ms);
        resting
    }

    /// The oldest sources that do not rest go first, for one that is let go of rests to the end, whoever is answered. None
    /// of `noted` goes: what was just noted would go at once.
    fn keep_to_the_bound(&mut self, noted: &[CaptureJob], now_ms: i64) {
        while self.sources.len() > MAX_SOURCES {
            let is_noted = |rowid: &i64| noted.iter().any(|job| job.rowid == *rowid);
            let others = self.sources.iter().filter(|(rowid, _)| !is_noted(rowid));
            let first =
                others.min_by_key(|(rowid, source)| (now_ms < source.rests_until_ms, **rowid));
            let Some((&first, _)) = first else {
                return;
            };
            self.sources.remove(&first);
        }
    }

    /// Seat h307's prototype. Of the sources of `queue` that rest while nobody was answered beside them, the oldest is let
    /// through once in `every_ms`: its extraction is a probe, and an answer to it ends the rests of the others
    /// ([`Self::note_answer`]). Returns the rest that the store holds of it and is to end.
    pub(super) fn probe(&mut self, queue: u64, every_ms: i64, now_ms: i64) -> Option<EndedRest> {
        let last = self.probed.get(&queue).copied().unwrap_or(i64::MIN);
        if every_ms <= 0 || now_ms.saturating_sub(last) < every_ms {
            return None;
        }
        let (&rowid, source) = self.sources.iter_mut().find(|(_, source)| {
            source.queue == queue && source.doubtful_rests > 0 && now_ms < source.rests_until_ms
        })?;
        let until_ms = std::mem::take(&mut source.rests_until_ms);
        let ended = EndedRest {
            rowid,
            job_id: source.job_id.clone(),
            until_ms,
        };
        if self.probed.len() >= MAX_ANSWERED_QUEUES {
            self.probed.pop_first();
        }
        self.probed.insert(queue, now_ms);
        Some(ended)
    }

    /// The sources of the rows `answered` were answered. Returns each one of the queue that another one was answered
    /// beside, and whose rest ends with that, if it still rests.
    pub(super) fn note_answer(
        &mut self,
        queue: u64,
        answered: &[i64],
        now_ms: i64,
    ) -> Vec<EndedRest> {
        if !answered.is_empty() {
            self.answered.insert(queue);
        }
        if self.answered.len() > MAX_ANSWERED_QUEUES {
            self.answered.pop_first();
        }
        let mut ended = Vec::new();
        for (&rowid, source) in &mut self.sources {
            if source.queue != queue || answered.iter().all(|answered| *answered == rowid) {
                continue;
            }
            source.another_was_answered = true;
            let mut until_ms = std::mem::take(&mut source.owed_until_ms);
            if std::mem::take(&mut source.doubtful_rests) > 0 {
                until_ms = std::mem::take(&mut source.rests_until_ms);
            }
            if now_ms < until_ms {
                ended.push(EndedRest {
                    rowid,
                    job_id: source.job_id.clone(),
                    until_ms,
                });
            } else {
                source.owed_until_ms = until_ms;
            }
        }
        ended
    }

    /// The store has not ended `rest`, so the source rests on, and the next answer ends the rest.
    pub(super) fn owe(&mut self, rest: &EndedRest) {
        let source = self.sources.get_mut(&rest.rowid);
        if let Some(source) = source.filter(|source| source.job_id == rest.job_id) {
            source.rests_until_ms = rest.until_ms;
            source.owed_until_ms = rest.until_ms;
        }
    }

    /// A claim at `now_ms` has set the ends of these pauses to the length of one from then, each given by its row and the
    /// end it had. An answer that ends a rest among them ends it by the end that the store holds now. A rest that is none
    /// of them and had the end that they have now is let go of: the pause of a recorded failure stands in its place.
    pub(super) fn note_capped_pauses(&mut self, had: &[(i64, i64)], now_ms: i64) {
        let capped_ms = now_ms.saturating_add(CAPTURE_FAILURE_PAUSE_MS);
        for (rowid, had_ms) in had {
            let Some(source) = self.sources.get_mut(rowid) else {
                continue;
            };
            for until_ms in [&mut source.rests_until_ms, &mut source.owed_until_ms] {
                if until_ms == had_ms {
                    *until_ms = capped_ms;
                } else if *until_ms == capped_ms {
                    *until_ms = 0;
                }
            }
        }
    }

    /// The source of `rowid` was read.
    pub(super) fn forget(&mut self, rowid: i64) {
        self.sources.remove(&rowid);
    }

    /// How many sources are held.
    #[cfg(test)]
    pub(super) fn held_for_test(&self) -> usize {
        self.sources.len()
    }

    /// The session was deleted, and its sources with it.
    pub(super) fn forget_session(&mut self, session_id: &str) {
        let session = key_of(session_id);
        self.sources.retain(|_, source| source.session != session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUEUE: u64 = 7;

    fn job(rowid: i64, failures: u32) -> CaptureJob {
        CaptureJob {
            job_id: format!("job-{rowid}"),
            project: String::new(),
            harness: "pi".to_owned(),
            session_id: format!("session-{rowid}"),
            message_id: String::new(),
            role: "user".to_owned(),
            text: "Use pnpm.".to_owned(),
            prepared: None,
            attempts: failures,
            failures,
            rowid,
        }
    }

    fn rows(resting: Vec<(&CaptureJob, i64)>) -> Vec<i64> {
        resting.into_iter().map(|(job, _)| job.rowid).collect()
    }

    /// Each end without an answer moves the stage on, and the third brings a rest. A recorded failure counts beside them.
    #[test]
    fn the_third_end_without_an_answer_brings_a_rest() {
        let mut unanswered = Unanswered::default();
        let jobs = [job(1, 0), job(2, 1), job(3, 3)];
        let stages = |unanswered: &Unanswered| jobs.each_ref().map(|job| unanswered.stage(job));
        assert_eq!(stages(&unanswered), [0, 1, 0]);
        for (stage, resting) in [
            ([1, 2, 1], vec![]),
            ([2, 0, 2], vec![2]),
            ([0, 1, 0], vec![1, 3]),
            ([1, 2, 1], vec![]),
        ] {
            assert_eq!(rows(unanswered.note_silence(QUEUE, &jobs, 0)), resting);
            assert_eq!(stages(&unanswered), stage);
        }
        unanswered.forget(1);
        assert_eq!(stages(&unanswered), [0, 2, 1]);
        unanswered.forget_session("session-3");
        assert_eq!(stages(&unanswered), [0, 2, 0]);
        assert_eq!(unanswered.held_for_test(), 1);
        let in_the_row_of_a_deleted_one = CaptureJob {
            job_id: "another".to_owned(),
            ..job(2, 0)
        };
        assert_eq!(unanswered.stage(&in_the_row_of_a_deleted_one), 0);
    }

    /// Where nobody is answered beside a source its rests grow from half an hour to a pause. An answer in the queue ends
    /// such a rest, once, and gives the source its place back. Behind it the next rest is the source's own: a whole pause,
    /// which no answer ends, and with the third of these it goes behind the others. An answer in another queue ends none.
    #[test]
    fn a_rest_that_an_outage_can_have_brought_is_short_and_ends_with_an_answer() {
        const HALF_AN_HOUR: i64 = 30 * 60 * 1000;
        const ANOTHER: &[i64] = &[2];
        let mut unanswered = Unanswered::default();
        let jobs = [job(1, 0)];
        let rest = |unanswered: &mut Unanswered| {
            let rests: Vec<_> = (0..3)
                .flat_map(|_| unanswered.note_silence(QUEUE, &jobs, 0))
                .map(|(_, until_ms)| until_ms)
                .collect();
            assert_eq!(rests.len(), 1, "one behind three ends: {rests:?}");
            rests[0]
        };
        for (half_hours, goes_behind) in [
            (1, false),
            (2, false),
            (4, true),
            (8, true),
            (12, true),
            (12, true),
        ] {
            assert_eq!(rest(&mut unanswered), half_hours * HALF_AN_HOUR);
            assert_eq!(unanswered.goes_behind(&jobs[0]), goes_behind);
        }
        // Neither an answer in another queue nor one for the source itself says that others are answered beside it.
        assert!(unanswered.note_answer(QUEUE + 1, ANOTHER, 1).is_empty());
        assert!(unanswered.note_answer(QUEUE, &[1], 1).is_empty());
        assert!(unanswered.note_answer(QUEUE, &[], 1).is_empty());
        assert!(unanswered.goes_behind(&jobs[0]));
        let ended = [EndedRest {
            rowid: 1,
            job_id: "job-1".to_owned(),
            until_ms: CAPTURE_FAILURE_PAUSE_MS,
        }];
        assert_eq!(unanswered.note_answer(QUEUE, &[1, 2], 1), ended);
        assert!(
            !unanswered.goes_behind(&jobs[0]),
            "an outage was the reason"
        );
        assert!(unanswered.note_answer(QUEUE, ANOTHER, 1).is_empty());
        // One that the store has not ended is ended by the next answer, and gives no place back a second time.
        unanswered.owe(&ended[0]);
        assert!(!unanswered.goes_behind(&jobs[0]));
        assert_eq!(unanswered.note_answer(QUEUE, ANOTHER, 1), ended);
        assert!(unanswered.note_answer(QUEUE, ANOTHER, 1).is_empty());
        unanswered.owe(&ended[0]);
        let behind_it = CAPTURE_FAILURE_PAUSE_MS;
        assert!(unanswered.note_answer(QUEUE, ANOTHER, behind_it).is_empty());
        for goes_behind in [false, false, true] {
            assert_eq!(rest(&mut unanswered), CAPTURE_FAILURE_PAUSE_MS);
            assert!(unanswered.note_answer(QUEUE, ANOTHER, 1).is_empty());
            assert_eq!(unanswered.goes_behind(&jobs[0]), goes_behind);
        }

        // An outage can go on behind such a rest, so the answer also gives back its place to one that rests no more.
        let mut unanswered = Unanswered::default();
        for _ in 0..10 {
            unanswered.note_silence(QUEUE, &jobs, 0);
        }
        assert!(unanswered.goes_behind(&jobs[0]));
        let behind_the_rest = 4 * HALF_AN_HOUR;
        assert!(
            unanswered
                .note_answer(QUEUE, ANOTHER, behind_the_rest)
                .is_empty()
        );
        assert!(!unanswered.goes_behind(&jobs[0]));

        // Two recorded failures and one end without an answer bring such a rest too. A third failure behind it brings a
        // pause of the store's own, and the answer ends none that is not the source's rest.
        let mut unanswered = Unanswered::default();
        let failed_twice = [job(1, 2)];
        let resting = unanswered.note_silence(QUEUE, &failed_twice, 0);
        assert_eq!(resting[0].1, HALF_AN_HOUR);
        assert!(
            unanswered
                .note_answer(QUEUE, ANOTHER, HALF_AN_HOUR)
                .is_empty()
        );

        // One that is answered beside from its first end on has whole pauses alone.
        let mut unanswered = Unanswered::default();
        assert!(unanswered.note_silence(QUEUE, &jobs, 0).is_empty());
        assert!(unanswered.note_answer(QUEUE, ANOTHER, 1).is_empty());
        assert!(unanswered.note_silence(QUEUE, &jobs, 0).is_empty());
        let resting = unanswered.note_silence(QUEUE, &jobs, 0);
        assert_eq!(resting[0].1, CAPTURE_FAILURE_PAUSE_MS);
    }

    /// A claim that has set the end of a rest to a pause from its own clock leaves the rest to the next answer, by the end
    /// that the store holds since. So does one that finds a rest which was over at an answer and stands ahead of its clock
    /// again. The end of a pause that a recorded failure has written since the rest is another one, so the rest keeps its
    /// own and ends no such pause, also where the claim gives that pause the very end that the rest had.
    #[test]
    fn a_rest_whose_end_a_claim_has_set_ends_by_that_end() {
        const HAD: i64 = CAPTURE_FAILURE_PAUSE_MS + FIRST_DOUBTFUL_REST_MS;
        const CAPPED: i64 = CAPTURE_FAILURE_PAUSE_MS + 5;
        for (first_answer_at, had_ms, claimed_at, ends) in [
            (None, HAD, 5, Some(CAPPED)),
            // The store fails to end the rest at the first answer.
            (Some(1), HAD, 5, Some(CAPPED)),
            (Some(HAD), HAD, 5, Some(CAPPED)),
            (None, HAD + 1, 5, Some(HAD)),
            (None, HAD + 1, FIRST_DOUBTFUL_REST_MS, None),
            (Some(1), HAD + 1, FIRST_DOUBTFUL_REST_MS, None),
        ] {
            let mut unanswered = Unanswered::default();
            let jobs = [job(1, 2)];
            let resting = unanswered.note_silence(QUEUE, &jobs, CAPTURE_FAILURE_PAUSE_MS);
            assert_eq!(resting[0].1, HAD);
            if let Some(at) = first_answer_at {
                let ended = unanswered.note_answer(QUEUE, &[2], at);
                assert_eq!(ended.len(), usize::from(at < HAD));
                ended.iter().for_each(|rest| unanswered.owe(rest));
            }
            unanswered.note_capped_pauses(&[(3, HAD), (1, had_ms)], claimed_at);
            let ended = unanswered.note_answer(QUEUE, &[2], claimed_at);
            let ended = ended.first().map(|rest| rest.until_ms);
            assert_eq!(ended, ends, "{first_answer_at:?}, {had_ms}, {claimed_at}");
        }
    }

    /// Behind a start of the daemon the dispatches of a source stand for its ends without an answer, but for those of its
    /// recorded failures, which count towards a rest as they do ahead of it. The rows with two and three of these are right
    /// for failures that came first; the store does not tell. They count as its own: an answer gives it no
    /// place back. An outage can go on behind the start, so its next rest is a whole pause only where another one of its
    /// queue was answered since, ahead of its recall or behind it, and half an hour where none was.
    #[test]
    fn the_dispatches_of_a_source_stand_for_its_ends_behind_a_start() {
        for (attempts, failures, stage, goes_behind) in [
            (1, 0, 1, false),
            (8, 0, 2, false),
            (8, 1, 2, false),
            (9, 0, 0, true),
            (9, 2, 0, true),
            (9, 3, 0, false),
            (10, 1, 1, true),
            (12, 3, 0, true),
        ] {
            let source = CaptureJob {
                attempts,
                ..job(1, failures)
            };
            for (is_answered_ahead, is_answered_beside, rest_ms) in [
                (true, false, CAPTURE_FAILURE_PAUSE_MS),
                (false, true, CAPTURE_FAILURE_PAUSE_MS),
                (false, false, FIRST_DOUBTFUL_REST_MS),
            ] {
                let mut unanswered = Unanswered::default();
                let queue = if is_answered_ahead { QUEUE } else { QUEUE + 1 };
                assert!(unanswered.note_answer(queue, &[2], 1).is_empty());
                assert!(unanswered.note_answer(QUEUE, &[], 1).is_empty());
                assert!(unanswered.has_forgotten(&source));
                let ripe = |got_no_answer| RipeSource {
                    rowid: source.rowid,
                    job_id: source.job_id.clone(),
                    attempts,
                    failures,
                    got_no_answer,
                };
                assert_eq!(unanswered.would_go_behind(&ripe(true)), goes_behind);
                assert!(!unanswered.would_go_behind(&ripe(false)));
                let jobs = std::slice::from_ref(&source);
                unanswered.recall(QUEUE, jobs, &[], 0);
                assert!(unanswered.has_forgotten(&source));
                unanswered.recall(QUEUE, jobs, &[source.rowid], 0);
                assert!(!unanswered.has_forgotten(&source));
                let turn = (unanswered.stage(&source), unanswered.goes_behind(&source));
                assert_eq!(turn, (stage, goes_behind), "{attempts}, {failures}");
                assert_eq!(unanswered.would_go_behind(&ripe(false)), goes_behind);
                if is_answered_beside {
                    assert!(unanswered.note_answer(QUEUE, &[2], 1).is_empty());
                    assert_eq!(unanswered.goes_behind(&source), goes_behind);
                }
                let rests: Vec<_> = (0..3)
                    .flat_map(|_| unanswered.note_silence(QUEUE, std::slice::from_ref(&source), 0))
                    .map(|(_, until_ms)| until_ms)
                    .collect();
                assert_eq!(rests, [rest_ms], "{attempts}, {failures}");
                if !is_answered_ahead && !is_answered_beside {
                    assert_eq!(unanswered.note_answer(QUEUE, &[2], 1).len(), 1);
                    assert_eq!(unanswered.goes_behind(&source), goes_behind);
                }
            }
        }
        assert!(!Unanswered::default().has_forgotten(&job(1, 2)));
    }

    /// The bound holds, and what was just noted of the oldest source stays. One that rests goes behind all that do not, for
    /// nothing would end its rest any more.
    #[test]
    fn what_is_held_has_a_bound() {
        let mut unanswered = Unanswered::default();
        let newer: Vec<_> = (10..)
            .take(MAX_SOURCES)
            .map(|rowid| job(rowid, 0))
            .collect();
        unanswered.note_silence(QUEUE, &newer, 0);
        unanswered.note_silence(QUEUE, &[job(1, 0)], 0);
        assert_eq!(unanswered.held_for_test(), MAX_SOURCES);
        assert_eq!(unanswered.stage(&job(1, 0)), 1);
        assert_eq!(unanswered.stage(&newer[0]), 0);

        let mut unanswered = Unanswered::default();
        let resting = [job(1, 2)];
        assert_eq!(rows(unanswered.note_silence(QUEUE, &resting, 0)), [1]);
        for noted in newer.chunks(MAX_SOURCES - 1) {
            unanswered.note_silence(QUEUE, noted, 0);
        }
        assert_eq!(unanswered.held_for_test(), MAX_SOURCES);
        assert_eq!(unanswered.stage(&newer[0]), 0);
        assert_eq!(unanswered.note_answer(QUEUE, &[2], 1).len(), 1);
        // The answer has ended its rest, and it is the oldest.
        unanswered.note_silence(QUEUE, &[job(5, 0)], 1);
        assert_eq!(unanswered.stage(&resting[0]), resting[0].failures);
    }

    /// Each place is taken by a source that rests, and a claim recalls the sources of its window. None of them loses its
    /// place to another one of the window, so all go behind the others, as they did ahead of the start.
    #[test]
    fn a_window_that_is_recalled_over_the_bound_is_held_whole() {
        let mut unanswered = Unanswered::default();
        let resting: Vec<_> = (100..)
            .take(MAX_SOURCES)
            .map(|rowid| job(rowid, 2))
            .collect();
        let rests = unanswered.note_silence(QUEUE, &resting, 0);
        assert_eq!(rests.len(), MAX_SOURCES);
        let window: Vec<_> = (1..=32)
            .map(|rowid| CaptureJob {
                attempts: 9,
                ..job(rowid, 0)
            })
            .collect();
        let rowids: Vec<_> = window.iter().map(|job| job.rowid).collect();
        unanswered.recall(QUEUE, &window, &rowids, 1);
        assert_eq!(unanswered.held_for_test(), MAX_SOURCES);
        assert!(window.iter().all(|job| unanswered.goes_behind(job)));
    }
}
