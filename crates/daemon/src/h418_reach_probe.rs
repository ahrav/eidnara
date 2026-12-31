// Seat h418 (outside, explore, fields): measurements of how fast a deletion and an expiry reach the captured
// sources, pass by pass. Research alone: this file stands on the seat's own branch and no ticket lands it.
// Included at the end of `source_capture_tests.rs`, whose helpers it uses. Each test is ignored and run by name.

fn h418_list(name: &str, default: &[usize]) -> Vec<usize> {
    match std::env::var(name) {
        Ok(text) => text
            .split(',')
            .filter_map(|it| it.trim().parse().ok())
            .collect(),
        Err(_) => default.to_vec(),
    }
}

/// Captures `texts` as user messages of `session`, in batches of the capture's own bound.
async fn h418_capture(handler: &Handler, project: &Path, session: &str, texts: &[String]) {
    let message = |(index, text): (usize, &String)| {
        let mut message = opencode_user(&format!("msg_{session}_{index}"), 1_700_000_000_000, text);
        message["info"]["sessionID"] = json!(session);
        message
    };
    let window: Vec<Value> = texts.iter().enumerate().map(message).collect();
    for batch in window.chunks(MAX_SOURCE_BATCH_UNITS) {
        let end = capture_job(handler, project, session, batch).await;
        assert_eq!(end, Count::Completed);
    }
}

/// A handler whose store holds `others` live captures of another session and `count` of [`SESSION`].
async fn h418_store(
    count: usize,
    others: usize,
) -> (Handler, tempfile::TempDir, PathBuf, Vec<LiveDescriptor>, f64) {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let began = std::time::Instant::now();
    if others > 0 {
        let live: Vec<String> = (0..others)
            .map(|index| format!("a line {index} that another session keeps"))
            .collect();
        h418_capture(&handler, &project, "ses_live", &live).await;
    }
    let captured = capture_texts(&handler, &project, &made_up(count)).await;
    let secs = began.elapsed().as_secs_f64();
    consumers_have_passed(&kernel_store(&handler));
    (handler, dir, project, captured, secs)
}

fn h418_standing(dir: &Path, rows: &[LiveDescriptor]) -> usize {
    stand(dir, rows).into_iter().filter(|stands| *stands).count()
}

/// How many of at most 64 evenly spaced rows of `rows` are read whole by their evidence id.
fn h418_read_sample(store: &KernelStore, rows: &[LiveDescriptor]) -> (usize, usize) {
    let step = (rows.len() / 64).max(1);
    let sample: Vec<LiveDescriptor> = rows.iter().step_by(step).cloned().collect();
    let read = evidence_is_live(store, &sample);
    (read.iter().filter(|it| **it).count(), sample.len())
}

fn h418_spacing() -> std::time::Duration {
    crate::memory_reviewer::lifecycle::SAMPLE_RETRY_INTERVAL
}

/// The files that a stopped delete left, pass by pass: what one pass takes, what it costs, and how many passes the
/// loop needs. `H418_N` lists the session's captures, `H418_M` the live captures of another session beside them.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_stopped_delete_drains_by_the_pass() {
    let others = h418_list("H418_M", &[0])[0];
    for count in h418_list("H418_N", &[300]) {
        let (handler, dir, project, captured, capture_s) = h418_store(count, others).await;
        let store = kernel_store(&handler);
        let began = std::time::Instant::now();
        end_session_with_no_hand_over(&store, &project);
        let end_s = began.elapsed().as_secs_f64();
        let (mut passes, mut work) = (0u32, std::time::Duration::ZERO);
        let mut left = h418_standing(dir.path(), &captured);
        assert_eq!(left, count);
        while left > 0 {
            let began = std::time::Instant::now();
            let advanced = maintain(&handler);
            let took = began.elapsed();
            passes += 1;
            work += took;
            let now = h418_standing(dir.path(), &captured);
            if passes <= 3 || now == 0 || passes % 16 == 0 {
                println!(
                    "H418 stopped-delete n={count} m={others} pass={passes} advanced={advanced} pass_ms={} went={} left={now}",
                    took.as_millis(),
                    left - now
                );
            }
            assert!(now < left, "a pass took none of {left} files");
            left = now;
        }
        let paced = work + h418_spacing() * (passes - 1);
        println!(
            "H418 stopped-delete-sum n={count} m={others} capture_s={capture_s:.1} end_s={end_s:.2} passes={passes} work_s={:.2} mean_pass_ms={:.1} paced_s={:.1}",
            work.as_secs_f64(),
            work.as_secs_f64() * 1000.0 / f64::from(passes),
            paced.as_secs_f64()
        );
    }
}

/// A whole delete through the daemon's own route: what the request takes and what stands behind its answer.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_delete_hands_over_in_its_request() {
    let others = h418_list("H418_M", &[0])[0];
    for count in h418_list("H418_N", &[300]) {
        let (handler, dir, _project, captured, capture_s) = h418_store(count, others).await;
        let began = std::time::Instant::now();
        let answer = delete_session(&handler, SESSION).await;
        let took = began.elapsed();
        let left = h418_standing(dir.path(), &captured);
        println!(
            "H418 delete n={count} m={others} capture_s={capture_s:.1} request_ms={} ok={} left={left} per_capture_us={:.0}",
            took.as_millis(),
            answer["ok"],
            took.as_secs_f64() * 1e6 / count as f64
        );
        let began = std::time::Instant::now();
        let advanced = maintain(&handler);
        println!(
            "H418 delete-next-pass n={count} m={others} advanced={advanced} pass_ms={}",
            began.elapsed().as_millis()
        );
    }
}

/// Captures whose thirty days have passed, pass by pass: how many a pass ends, how many passes the loop needs, and
/// whether a capture that no pass has reached is still read whole.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_expiry_drains_by_the_pass() {
    let others = h418_list("H418_M", &[0])[0];
    for count in h418_list("H418_N", &[300]) {
        let (handler, _dir, _project, captured, capture_s) = h418_store(count, others).await;
        let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
        let early = maintain(&handler);
        let later = now_ms() + crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS + 60 * 60 * 1_000;
        let (mut passes, mut work) = (0u32, std::time::Duration::ZERO);
        let mut live = live_for_session(&store, SESSION).len();
        assert_eq!(live, count);
        println!("H418 expiry n={count} m={others} pass=0 a_pass_today_advanced={early} live={live}");
        while live > 0 {
            let began = std::time::Instant::now();
            let advanced = sweep_at(&memory, &store, later);
            let took = began.elapsed();
            passes += 1;
            work += took;
            let now = live_for_session(&store, SESSION).len();
            if passes <= 3 || now == 0 || passes % 16 == 0 {
                let (read, of) = h418_read_sample(&store, &captured);
                println!(
                    "H418 expiry n={count} m={others} pass={passes} advanced={advanced} pass_ms={} ended={} live={now} sample_read_whole={read}/{of}",
                    took.as_millis(),
                    live - now
                );
            }
            assert!(now < live, "a pass ended none of {live} captures");
            live = now;
        }
        let paced = work + h418_spacing() * (passes - 1);
        println!(
            "H418 expiry-sum n={count} m={others} capture_s={capture_s:.1} passes={passes} work_s={:.2} mean_pass_ms={:.1} paced_s={:.1}",
            work.as_secs_f64(),
            work.as_secs_f64() * 1000.0 / f64::from(passes),
            paced.as_secs_f64()
        );
    }
}

/// The same stopped delete under the daemon's own maintenance loop on the real clock: a line each time the count of
/// standing files changes, with the seconds since the loop began.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_stopped_delete_under_the_real_loop() {
    let others = h418_list("H418_M", &[0])[0];
    for count in h418_list("H418_N", &[300]) {
        let (handler, dir, project, captured, _) = h418_store(count, others).await;
        let store = kernel_store(&handler);
        end_session_with_no_hand_over(&store, &project);
        let cancel = CancellationToken::new();
        let began = std::time::Instant::now();
        let looped = tokio::spawn(crate::memory_reviewer::lifecycle::run(
            Arc::default(),
            handler.store().unwrap(),
            Arc::clone(&handler.kernel),
            Arc::clone(&handler.source_capture),
            crate::memory_reviewer::lifecycle::CandidateStep {
                counts: Arc::default(),
                enabled: Arc::new(|| false),
                sweep: Default::default(),
            },
            cancel.clone(),
        ));
        let mut left = count;
        let mut steps = 0u32;
        while left > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            let now = h418_standing(dir.path(), &captured);
            if now != left {
                steps += 1;
                println!(
                    "H418 real-loop n={count} m={others} at_s={:.1} step={steps} went={} left={now}",
                    began.elapsed().as_secs_f64(),
                    left - now
                );
                left = now;
            }
        }
        println!(
            "H418 real-loop-sum n={count} m={others} steps={steps} last_file_gone_at_s={:.1}",
            began.elapsed().as_secs_f64()
        );
        cancel.cancel();
        looped.await.unwrap();
    }
}

/// What one pass costs where it has nothing to do, by the live captures in the store: `H418_M` lists the sizes. Each
/// size makes five passes behind one that settles the store.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_idle_pass_costs_by_the_store() {
    for others in h418_list("H418_M", &[0, 1000]) {
        let (handler, dir, _project, _captured, capture_s) = h418_store(1, others).await;
        let objects = std::fs::read_dir(dir.path().join("kernel/artifacts/objects"))
            .map(|shards| {
                shards
                    .flatten()
                    .map(|shard| std::fs::read_dir(shard.path()).map_or(0, |files| files.count()))
                    .sum::<usize>()
            })
            .unwrap_or(0);
        let settled = maintain(&handler);
        let mut passes = Vec::new();
        for _ in 0..5 {
            let began = std::time::Instant::now();
            let advanced = maintain(&handler);
            passes.push((began.elapsed().as_secs_f64() * 1000.0, advanced));
        }
        let mut millis: Vec<f64> = passes.iter().map(|(ms, _)| *ms).collect();
        millis.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "H418 idle-pass m={others} objects={objects} capture_s={capture_s:.1} first_advanced={settled} any_advanced={} pass_ms_min={:.1} median={:.1} max={:.1} per_object_us={:.1}",
            passes.iter().any(|(_, advanced)| *advanced),
            millis[0],
            millis[2],
            millis[4],
            millis[2] * 1000.0 / objects.max(1) as f64
        );
    }
}

/// What a capture of another session waits while passes drain a backlog: one capture job after another on this task,
/// each of one new message, while a blocking thread makes pass after pass over the expired captures of [`SESSION`]
/// (`H418_N`) with no pause between them. Prints the jobs' times: count, median, 99th and longest.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "h418: a measurement, run by name"]
async fn h418_a_capture_beside_the_drain() {
    for count in h418_list("H418_N", &[2000]) {
        let (handler, _dir, project, _captured, _) = h418_store(count, 0).await;
        let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
        let later = now_ms() + crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS + 60 * 60 * 1_000;
        // The same jobs with no pass beside them.
        let mut quiet = Vec::new();
        for index in 0..200 {
            let text = vec![format!("a quiet line {index} of a neighbour")];
            let began = std::time::Instant::now();
            h418_capture(&handler, &project, "ses_quiet", &text[..]).await;
            quiet.push(began.elapsed().as_secs_f64() * 1000.0);
        }
        let drained = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::clone(&drained);
        let (pass_memory, pass_store) = (Arc::clone(&memory), Arc::clone(&store));
        let passes = tokio::task::spawn_blocking(move || {
            let began = std::time::Instant::now();
            let mut passes = 0u32;
            while !live_for_session(&pass_store, SESSION).is_empty() {
                sweep_at(&pass_memory, &pass_store, later);
                passes += 1;
            }
            done.store(true, std::sync::atomic::Ordering::SeqCst);
            (passes, began.elapsed().as_secs_f64())
        });
        let mut beside = Vec::new();
        let mut index = 0;
        while !drained.load(std::sync::atomic::Ordering::SeqCst) {
            let text = vec![format!("a line {index} of a neighbour beside the drain")];
            let began = std::time::Instant::now();
            h418_capture(&handler, &project, "ses_beside", &text[..]).await;
            beside.push(began.elapsed().as_secs_f64() * 1000.0);
            index += 1;
        }
        let (passes, drain_s) = passes.await.unwrap();
        for (name, times) in [("quiet", &mut quiet), ("beside", &mut beside)] {
            times.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize];
            println!(
                "H418 capture-{name} n={count} jobs={} median_ms={:.2} p99_ms={:.2} max_ms={:.2} passes={passes} drain_s={drain_s:.2}",
                times.len(),
                at(0.5),
                at(0.99),
                at(1.0)
            );
        }
    }
}
