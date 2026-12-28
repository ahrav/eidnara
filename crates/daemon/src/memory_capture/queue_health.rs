//! The capture queue in the health report. One task samples its counts from the store on a timer and keeps the last
//! sample in memory; `health()` serves that one and asks the store nothing.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use host_runtime::reportln;
use memory_store::MemoryStore;
use memory_store::memory_capture::CaptureQueueOverview;
use serde_json::{Value, json};
use tokio::time::Instant;

use super::NativeCaptureState;
use crate::kernel_routes::health::{SAMPLE_INTERVAL, SAMPLE_RETRY_INTERVAL, SAMPLE_STALE_AFTER};
use crate::{TaskAdmission, now_ms};

/// How long a read may take and still leave a sample.
const READ_BOUND: Duration = Duration::from_secs(1);

/// The last sample as the health report carries it, and when it is too old to serve.
#[derive(Default)]
pub(crate) struct CaptureQueueHealth(Mutex<Option<(Value, Instant)>>);

impl CaptureQueueHealth {
    pub(crate) fn reported(&self) -> Option<Value> {
        let last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (queue, stale_at) = last.as_ref()?;
        (Instant::now() < *stale_at).then(|| queue.clone())
    }

    fn keep(&self, sample: Option<(Value, Instant)>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = sample;
    }
}

/// The `memory_capture` block: counts, ages and waits over every project, with no text, no error code and no name.
fn block(queue: &CaptureQueueOverview, sampled_at_ms: i64) -> Value {
    json!({
        "waiting": queue.waiting,
        "leased": queue.leased,
        "retrying": queue.retrying,
        "paused": queue.paused,
        "prepared": queue.prepared,
        "oldest_pending_age_ms": queue.oldest_pending_age_ms,
        "next_pause_end_in_ms": queue.next_pause_end_in_ms,
        "stored": queue.stored_since_open,
        "given_up": queue.given_up,
        "ended": queue.ended_since_open,
        "refused": queue.refused_since_open,
        "sampled_at_ms": sampled_at_ms.max(0),
    })
}

pub(crate) struct CaptureQueueSampler {
    pub(crate) native: Arc<Mutex<NativeCaptureState>>,
    pub(crate) health: Arc<CaptureQueueHealth>,
    pub(crate) admission: TaskAdmission,
}

impl CaptureQueueSampler {
    /// Takes one sample and returns whether it left one. A read that fails leaves none. One that outlasts
    /// [`READ_BOUND`] leaves none from the end of that bound, and this waits for it, so that no other starts beside it.
    pub(crate) async fn sample(&self, store: &Arc<MemoryStore>) -> bool {
        let leased = self
            .native
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .leased_rows();
        let now = now_ms();
        let started = Instant::now();
        let store = Arc::clone(store);
        let read = move || {
            let queue = store.memory_capture_overview(now, &leased);
            (queue, started.elapsed())
        };
        let Some(mut read) = self.admission.spawn_blocking(read) else {
            return false;
        };
        // A read that ends late can still be found done ahead of the timer, so its own time decides. The line below holds
        // no word of the database's error, which can quote a statement and its codes.
        let (failure, is_out) = match tokio::time::timeout(READ_BOUND, &mut read).await {
            Ok(Ok((Ok(queue), took))) if took <= READ_BOUND => {
                let stale_at = started + SAMPLE_STALE_AFTER;
                self.health.keep(Some((block(&queue, now), stale_at)));
                return true;
            }
            Ok(Ok((Err(_), _))) => ("the store refused it", false),
            Ok(Err(_)) => ("its task ended early", false),
            Ok(Ok(_)) => ("it took longer than one second", false),
            Err(_) => ("it took longer than one second", true),
        };
        self.health.keep(None);
        reportln!("daemon: a read of the memory capture queue left no sample: {failure}");
        if is_out {
            let _ = read.await;
        }
        false
    }

    /// Samples `store` until the admission's cancel.
    pub(crate) async fn run(self, store: Arc<MemoryStore>) {
        let cancel = &self.admission.cancel;
        loop {
            let sampled = tokio::select! {
                () = cancel.cancelled() => return,
                sampled = self.sample(&store) => sampled,
            };
            let interval = if sampled {
                SAMPLE_INTERVAL
            } else {
                SAMPLE_RETRY_INTERVAL
            };
            tokio::select! {
                () = cancel.cancelled() => return,
                () = tokio::time::sleep(interval) => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use memory_store::memory_capture::{CaptureEnqueue, CaptureSource};
    use tokio_util::{sync::CancellationToken, task::TaskTracker};

    use super::*;
    use crate::tests::hold_connection;

    /// A sampler over a store of its own. Under the paused clock a sleep of the test ends behind each read that is out,
    /// since tokio does not move the clock while work runs on the blocking pool.
    struct Fixture {
        store: Arc<MemoryStore>,
        health: Arc<CaptureQueueHealth>,
        cancel: CancellationToken,
        reads: TaskTracker,
        _dir: tempfile::TempDir,
    }

    impl Fixture {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            Self {
                store: Arc::new(MemoryStore::open_for_test(dir.path(), "capture")),
                health: Arc::default(),
                cancel: CancellationToken::new(),
                reads: TaskTracker::new(),
                _dir: dir,
            }
        }

        fn sampler(&self) -> CaptureQueueSampler {
            CaptureQueueSampler {
                native: Arc::default(),
                health: Arc::clone(&self.health),
                admission: TaskAdmission {
                    gate: Arc::default(),
                    cancel: self.cancel.clone(),
                    tasks: self.reads.clone(),
                },
            }
        }

        fn run(&self) -> tokio::task::JoinHandle<()> {
            tokio::spawn(self.sampler().run(Arc::clone(&self.store)))
        }

        fn enqueue(&self, message_id: &str) {
            let source = CaptureSource {
                project: "/project",
                harness: "pi",
                session_id: "session",
                message_id,
                role: "user",
                text: "Run the linter before each commit.",
            };
            let enqueued = self.store.enqueue_memory_capture(source, now_ms()).unwrap();
            assert!(matches!(enqueued, CaptureEnqueue::Accepted { .. }));
        }

        /// The count of waiting sources in the last sample; `None` where none is served.
        fn waiting(&self) -> Option<u64> {
            Some(self.health.reported()?["waiting"].as_u64().unwrap())
        }

        fn sql(&self, sql: &str) {
            self.store.execute_tag_sql_for_test(sql).unwrap();
        }
    }

    async fn sleep_ms(ms: u64) {
        tokio::time::sleep(Duration::from_millis(ms)).await;
    }

    /// Moves the clock while a read is out, and lets the sampler act on it.
    async fn advance_ms(ms: u64) {
        tokio::time::advance(Duration::from_millis(ms)).await;
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
    }

    /// The figures are 30 s behind a sample and 5 s behind a failed read. The end of the daemon ends the task and leaves
    /// the last sample.
    #[tokio::test(start_paused = true)]
    async fn the_sampler_reads_at_once_then_by_what_the_last_read_left() {
        let queue = Fixture::new();
        let task = queue.run();
        assert_eq!(queue.waiting(), None);
        sleep_ms(100).await;
        assert_eq!(queue.waiting(), Some(0));

        queue.enqueue("first");
        sleep_ms(29_800).await;
        assert_eq!(queue.waiting(), Some(0), "29.9 s behind the first read");
        sleep_ms(200).await;
        assert_eq!(queue.waiting(), Some(1), "30.1 s behind the first read");

        queue.sql("ALTER TABLE memory_capture_jobs RENAME TO away");
        sleep_ms(30_000).await;
        assert_eq!(queue.waiting(), None, "a failed read leaves no sample");
        queue.sql("ALTER TABLE away RENAME TO memory_capture_jobs");
        sleep_ms(4_800).await;
        assert_eq!(queue.waiting(), None, "4.9 s behind the failed read");
        sleep_ms(200).await;
        assert_eq!(queue.waiting(), Some(1), "5.1 s behind the failed read");

        // The next read is 29.9 s off, so only the cancel can end the task within a millisecond.
        queue.cancel.cancel();
        let ended = tokio::time::timeout(Duration::from_millis(1), task).await;
        ended.expect("the cancel ends the task").unwrap();
        assert_eq!(queue.waiting(), Some(1));
    }

    /// The read holds out for half a second, and its ages count from the clock ahead of it, as its five minutes do. A
    /// reading or a period taken behind the read would come out half a second later.
    #[tokio::test(start_paused = true)]
    async fn a_sample_is_as_old_as_the_start_of_its_read() {
        let queue = Fixture::new();
        let (release, holder) = hold_connection(&queue.store);
        let task = queue.run();
        advance_ms(0).await;
        assert_eq!(queue.reads.len(), 1);
        advance_ms(500).await;
        let behind_the_start = now_ms();
        std::thread::sleep(Duration::from_millis(20));
        release.send(()).unwrap();
        holder.join().unwrap();
        sleep_ms(1).await;
        let sampled_at_ms = queue.health.reported().unwrap()["sampled_at_ms"].as_i64();
        assert!(sampled_at_ms.unwrap() <= behind_the_start);
        queue.cancel.cancel();
        task.await.unwrap();
        advance_ms(299_498).await;
        assert_eq!(queue.waiting(), Some(0));
        advance_ms(1).await;
        assert_eq!(queue.waiting(), None);
    }

    /// The clock passes the read's second while the read is out, and the read ends ahead of the sampler's next turn, so
    /// both its result and the timer are there. A sampler that took the result for a read in time would serve it.
    #[tokio::test(start_paused = true)]
    async fn a_read_found_done_behind_its_second_leaves_no_sample() {
        let queue = Fixture::new();
        let (release, holder) = hold_connection(&queue.store);
        let task = queue.run();
        advance_ms(0).await;
        assert_eq!(queue.reads.len(), 1);
        let mut advance = std::pin::pin!(tokio::time::advance(Duration::from_millis(1_001)));
        // The first poll moves the clock and lets no other task run.
        std::future::poll_fn(|context| {
            let _ = advance.as_mut().poll(context);
            std::task::Poll::Ready(())
        })
        .await;
        release.send(()).unwrap();
        holder.join().unwrap();
        while !queue.reads.is_empty() {
            std::thread::sleep(Duration::from_millis(1));
        }
        std::thread::sleep(Duration::from_millis(50));
        advance.await;
        sleep_ms(100).await;
        assert_eq!(queue.waiting(), None);
        queue.cancel.cancel();
        task.await.unwrap();
    }

    /// A read that waits for the store's connection leaves the sample before it for one second and none behind that. No
    /// other read starts while it is out, and what it brings in the end is dropped. A sampler that let go of a slow read
    /// would have a second one out, and one that took its late result would serve it.
    #[tokio::test(start_paused = true)]
    async fn a_read_longer_than_a_second_leaves_no_sample_and_no_second_read() {
        let queue = Fixture::new();
        let task = queue.run();
        sleep_ms(100).await;
        assert_eq!(queue.waiting(), Some(0));

        let (release, holder) = hold_connection(&queue.store);
        advance_ms(29_900).await;
        assert_eq!(queue.reads.len(), 1, "the second read is out");
        advance_ms(999).await;
        assert_eq!(queue.waiting(), Some(0), "within its second");
        advance_ms(1).await;
        assert_eq!(queue.waiting(), None, "at the end of its second");
        // No more than leaves the late result young enough to be served, were it kept.
        for _ in 0..5 {
            advance_ms(30_000).await;
            assert_eq!(queue.reads.len(), 1);
        }

        release.send(()).unwrap();
        holder.join().unwrap();
        sleep_ms(4_900).await;
        assert_eq!(queue.waiting(), None, "the late result is dropped");
        sleep_ms(200).await;
        assert_eq!(
            queue.waiting(),
            Some(0),
            "5 s behind the end of the slow read"
        );
        queue.cancel.cancel();
        task.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_sample_older_than_five_minutes_is_not_served() {
        let queue = Fixture::new();
        let ahead = now_ms();
        assert!(queue.sampler().sample(&queue.store).await);
        let sampled_at_ms = queue.health.reported().unwrap()["sampled_at_ms"].as_i64();
        assert!((ahead..=now_ms()).contains(&sampled_at_ms.unwrap()));
        advance_ms(299_999).await;
        assert_eq!(queue.waiting(), Some(0));
        advance_ms(1).await;
        assert_eq!(queue.waiting(), None);
    }

    /// A read that the store refuses is logged in one line, which says which way no sample was left and holds no word of
    /// the database. The table of the queue is away here, and SQLite names it in the error that the store hands back,
    /// which is this test's control. A sampler that logged nothing, or the error as the store words it, fails here. The
    /// daemon's log is the standard error of its process, so the line is read from a child of this test binary.
    #[tokio::test(start_paused = true)]
    async fn a_refused_read_is_logged_in_one_line_without_a_word_of_the_database() {
        const CHILD: &str = "EIDNARA_TEST_CAPTURE_QUEUE_LOG_CHILD";
        const END: &str = "end of the child's reports";
        if std::env::var_os(CHILD).is_some() {
            // The bound of the child: its parent reads until the last report below or the end of the child.
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(60));
                std::process::exit(1);
            });
            let queue = Fixture::new();
            queue.sql("ALTER TABLE memory_capture_jobs RENAME TO away");
            let refused = queue.store.memory_capture_overview(0, &Default::default());
            let refusal = refused.unwrap_err().to_string();
            assert!(refusal.contains("memory_capture_jobs"), "{refusal}");
            assert!(!queue.sampler().sample(&queue.store).await);
            // The writer's queue keeps order, so the sampler's line stands ahead of this one. The process stays until the
            // parent has read it: an exit drops what is still queued.
            reportln!("{END}");
            std::io::stdin().read_line(&mut String::new()).unwrap();
            return;
        }
        // libtest names tests without the crate segment that `module_path!` includes.
        let (_, module) = module_path!().split_once("::").unwrap();
        let name = stringify!(a_refused_read_is_logged_in_one_line_without_a_word_of_the_database);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
            .env(CHILD, "1")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
        let mut logged = String::new();
        while !logged.ends_with(&format!("{END}\n")) {
            if std::io::BufRead::read_line(&mut log, &mut logged).unwrap() == 0 {
                break;
            }
        }
        // `wait_with_output` closes the child's standard input first.
        let child = child.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&child.stdout);
        assert!(
            child.status.success() && stdout.contains("1 passed"),
            "{stdout}\n{logged}"
        );
        let of_the_queue: Vec<&str> = logged
            .lines()
            .filter(|line| line.contains("capture queue"))
            .collect();
        let line =
            "daemon: a read of the memory capture queue left no sample: the store refused it";
        assert!(
            matches!(of_the_queue[..], [one] if one.ends_with(line)),
            "{logged}"
        );
        assert!(!logged.contains("memory_capture_jobs"), "{logged}");
    }

    /// Each field has a value of its own, so one in the place of another shows, and a clock ahead of 1970 reads 0.
    #[test]
    fn the_block_names_each_count_of_the_overview() {
        let overview = CaptureQueueOverview {
            waiting: 1,
            leased: 2,
            retrying: 3,
            paused: 4,
            prepared: 5,
            oldest_pending_age_ms: 6,
            next_pause_end_in_ms: 7,
            stored_since_open: 8,
            given_up: 9,
            ended_since_open: 10,
            refused_since_open: 11,
        };
        let expected = |sampled_at_ms: i64| {
            json!({
                "waiting": 1, "leased": 2, "retrying": 3, "paused": 4, "prepared": 5,
                "oldest_pending_age_ms": 6, "next_pause_end_in_ms": 7,
                "stored": 8, "given_up": 9, "ended": 10, "refused": 11,
                "sampled_at_ms": sampled_at_ms,
            })
        };
        assert_eq!(
            block(&overview, 1_798_337_218_984),
            expected(1_798_337_218_984)
        );
        assert_eq!(block(&overview, -5), expected(0));
    }
}
