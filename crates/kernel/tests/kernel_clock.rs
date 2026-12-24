#![cfg(feature = "test-support")]

//! The kernel store's review staging under a wall clock that steps. The kernel reads its own clock inside a
//! staging call, so those tests step it through `kernel::test_clock`, which is process-wide: the tests of this
//! file take one lock. The cleanup calls take their clock as an argument, and the test passes the reading.

use std::sync::{Mutex, MutexGuard};

use kernel::{
    ByteRange, ExtractedFact, KernelStore, ReviewBinding, ReviewOwner, ReviewPayload,
    ReviewStagingSpec, ReviewSubject, SourceDependency, SourceSpan, StagingTerminalState,
    SubjectOrigin,
};

const MINUTE_MS: i64 = 60 * 1_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;

static CLOCK: Mutex<()> = Mutex::new(());

/// The kernel's wall clock stepped by `step_ms` until this is dropped.
struct Stepped {
    step_ms: i64,
    _serial: MutexGuard<'static, ()>,
}

impl Stepped {
    fn by(step_ms: i64) -> Self {
        let serial = CLOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        kernel::test_clock::step(step_ms);
        Self {
            step_ms,
            _serial: serial,
        }
    }

    /// Steps the clock by `step_ms` more.
    fn step(&mut self, step_ms: i64) {
        kernel::test_clock::step(step_ms);
        self.step_ms += step_ms;
    }
}

impl Drop for Stepped {
    fn drop(&mut self) {
        kernel::test_clock::step(-self.step_ms);
    }
}

/// The reading of the clock the kernel reads, the host's and the test's step.
fn clock_ms() -> i64 {
    let host: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    host + kernel::wall_clock_step_ms()
}

fn source(id: &str, revision: i64) -> SourceDependency {
    SourceDependency {
        source_kind: "conversation".to_string(),
        source_id: id.to_string(),
        source_revision: revision,
    }
}

fn job_binding() -> ReviewBinding {
    ReviewBinding {
        project_digest: "0a".repeat(32),
        domain_id: "domain-1".to_string(),
        owner: ReviewOwner::Job {
            job_id: "job-1".to_string(),
        },
        subject_source: source("session-1", 3),
        reference_sources: vec![source("notes", 2)],
    }
}

/// A review job's subject, staged with the reading `recorded_at` under the deadline its reservation stored.
fn subject_spec(recorded_at: i64, queue_deadline_at: i64) -> ReviewStagingSpec {
    ReviewStagingSpec {
        extraction_run_id: "run-1".to_string(),
        candidate_id: "subject-1".to_string(),
        producer: "history-summarizer".to_string(),
        binding: job_binding(),
        payload: ReviewPayload::Subject(ReviewSubject {
            facts: vec![ExtractedFact {
                text: "the build uses bun".to_string(),
                spans: vec![SourceSpan {
                    alias: "s1".to_string(),
                    start: 0,
                    end: 12,
                }],
            }],
            origins: vec![SubjectOrigin {
                alias: "s1".to_string(),
                message_id: "m1".to_string(),
                ordinal: 1,
                block_ids: vec!["m1#0".to_string()],
                block_hashes: vec!["0".repeat(64)],
                ranges: vec![ByteRange { start: 0, end: 12 }],
            }],
        }),
        recorded_at,
        queue_deadline_at,
        dependencies: None,
    }
}

/// A fold reserves its review job, which stores the job's queue deadline as the clock's reading and 24 hours
/// (`crates/memory-store/src/memory_reviewer_jobs.rs`), and the clock is set back an hour before the fold hands
/// the job's subject to the kernel with a fresh reading and that stored deadline
/// (`crates/daemon/src/memory_reviewer/handoff.rs`). The deadline now lies more than 24 hours past the reading,
/// and the kernel refuses the staging as invalid until the clock has passed the reservation again; the daemon
/// keeps the fold unpublished and asks again behind a backoff (`history_summarizer.rs`, "memory_reviewer
/// republish").
#[test]
fn a_review_subject_reserved_before_the_clock_was_set_back_is_staged() {
    let directory = tempfile::tempdir().unwrap();
    let mut clock = Stepped::by(0);
    let store = KernelStore::open(directory.path()).unwrap();
    let queue_deadline_at = clock_ms() + DAY_MS;

    clock.step(-HOUR_MS);

    let mut refused = Vec::new();
    for minutes_behind_the_step in [0, 30, 59] {
        if let Err(refusal) = store.stage_review_input(subject_spec(clock_ms(), queue_deadline_at))
        {
            refused.push((minutes_behind_the_step, refusal.to_string()));
        }
        clock.step(if minutes_behind_the_step == 0 { 30 } else { 29 } * MINUTE_MS);
    }
    assert_eq!(
        refused,
        Vec::<(i64, String)>::new(),
        "(minutes behind the step, the kernel's refusal) of each staging of the reserved subject"
    );
}

/// A review subject is staged and sealed, with 24 hours to its deadline. One pass of the daemon's cleanup
/// (`kernel_slice` in `crates/daemon/src/memory_reviewer/lifecycle.rs`, every 30 seconds) reads a clock 31 days
/// ahead, and the clock is right again a minute later. The pass deleted the sealed run on that one reading, as
/// one aged 30 days, and the review that was to read it finds no row.
#[test]
fn a_sealed_review_subject_is_read_behind_one_cleanup_pass_under_a_clock_31_days_ahead() {
    let directory = tempfile::tempdir().unwrap();
    let _clock = Stepped::by(0);
    let store = KernelStore::open(directory.path()).unwrap();
    let staged_at = clock_ms();
    let reference = store
        .stage_review_input(subject_spec(staged_at, staged_at + DAY_MS))
        .unwrap();
    store
        .finish_staging_run("run-1", StagingTerminalState::Completed, staged_at)
        .unwrap();
    store
        .read_review_input(&reference, &job_binding(), staged_at)
        .expect("the sealed subject reads before the pass");

    let pass = store
        .run_staging_maintenance(staged_at + 31 * DAY_MS)
        .unwrap();

    let read = store
        .read_review_input(&reference, &job_binding(), staged_at + MINUTE_MS)
        .map(|_| ())
        .map_err(|refusal| refusal.to_string());
    assert_eq!(
        (pass.deleted_runs, read),
        (0, Ok(())),
        "(the runs the pass deleted, the read of the subject a minute after it was sealed)"
    );
}
