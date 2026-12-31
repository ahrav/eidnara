// Seat h418 (outside, explore, fields): measurements of how fast a deletion and an expiry reach the captured
// sources, pass by pass. Research alone: this file stands on the seat's own branch and no ticket lands it.
// Included at the end of `source_capture_tests.rs`, whose helpers it uses. Each test is ignored and run by name.

/// Captures of one made-up session beside [`SESSION`]: a session's capture job takes longer the more the session holds.
const H418_SESSION_UNITS: usize = 1_000;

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
async fn h418_capture(
    handler: &Handler,
    project: &Path,
    session: &str,
    first: usize,
    texts: &[String],
) {
    let message = |(index, text): (usize, &String)| {
        let id = format!("msg_{session}_{}", first + index);
        let mut message = opencode_user(&id, 1_700_000_000_000, text);
        message["info"]["sessionID"] = json!(session);
        message
    };
    let window: Vec<Value> = texts.iter().enumerate().map(message).collect();
    for batch in window.chunks(MAX_SOURCE_BATCH_UNITS) {
        let end = capture_job(handler, project, session, batch).await;
        assert_eq!(end, Count::Completed);
    }
}

/// Captures `total` texts, each of its own bytes, over sessions named `{prefix}_{k}` of [`H418_SESSION_UNITS`] each.
async fn h418_spread(handler: &Handler, project: &Path, prefix: &str, total: usize) {
    let (mut done, mut session) = (0, 0);
    while done < total {
        let take = (total - done).min(H418_SESSION_UNITS);
        let texts: Vec<String> = (done..done + take)
            .map(|index| format!("a line {index} that the session {prefix} {session} keeps"))
            .collect();
        h418_capture(handler, project, &format!("{prefix}_{session}"), done, &texts).await;
        done += take;
        session += 1;
    }
}

/// A handler whose store holds `others` live captures of other sessions and `count` of [`SESSION`].
async fn h418_store(
    count: usize,
    others: usize,
) -> (Handler, tempfile::TempDir, PathBuf, Vec<LiveDescriptor>, f64) {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let began = std::time::Instant::now();
    h418_spread(&handler, &project, "ses_live", others).await;
    let captured = capture_texts(&handler, &project, &made_up(count)).await;
    let secs = began.elapsed().as_secs_f64();
    consumers_have_passed(&kernel_store(&handler));
    (handler, dir, project, captured, secs)
}

fn h418_standing(dir: &Path, rows: &[LiveDescriptor]) -> usize {
    stand(dir, rows).into_iter().filter(|stands| *stands).count()
}

/// The files under the Kernel's artifact objects.
fn h418_objects(dir: &Path) -> usize {
    std::fs::read_dir(dir.join("kernel/artifacts/objects"))
        .map(|shards| {
            shards
                .flatten()
                .map(|shard| std::fs::read_dir(shard.path()).map_or(0, |files| files.count()))
                .sum::<usize>()
        })
        .unwrap_or(0)
}

/// The live evidence rows of harness captures, of every session, by the store's own file.
fn h418_live_captures(dir: &Path) -> usize {
    let raw = rusqlite::Connection::open(dir.join("kernel/kernel.sqlite")).unwrap();
    let live: i64 = raw
        .query_row(
            "SELECT COUNT(*) FROM evidence_meta
             WHERE retention_class='harness_capture' AND invalidated_commit_seq IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    usize::try_from(live).unwrap()
}

/// How many of at most 64 evenly spaced rows of `rows` are read whole by their evidence id.
fn h418_read_sample(store: &KernelStore, rows: &[LiveDescriptor]) -> (usize, usize) {
    let step = rows.len().div_ceil(64).max(1);
    let sample: Vec<LiveDescriptor> = rows.iter().step_by(step).cloned().collect();
    let read = evidence_is_live(store, &sample);
    (read.iter().filter(|it| **it).count(), sample.len())
}

fn h418_spacing() -> std::time::Duration {
    crate::memory_reviewer::lifecycle::SAMPLE_RETRY_INTERVAL
}

fn h418_drain_ms() -> String {
    std::env::var("H418_DRAIN_MS").unwrap_or_else(|_| "0".to_owned())
}

fn h418_max_passes() -> u32 {
    std::env::var("H418_MAX_PASSES")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(u32::MAX)
}

/// The files that a stopped delete left, pass by pass: what one pass takes, what it costs, and how many passes the
/// loop needs. `H418_N` lists the session's captures, `H418_M` the live captures of other sessions beside them.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_stopped_delete_drains_by_the_pass() {
    let others = h418_list("H418_M", &[0])[0];
    let drain = h418_drain_ms();
    for count in h418_list("H418_N", &[300]) {
        let (handler, dir, project, captured, capture_s) = h418_store(count, others).await;
        let store = kernel_store(&handler);
        let began = std::time::Instant::now();
        end_session_with_no_hand_over(&store, &project);
        let end_s = began.elapsed().as_secs_f64();
        let (mut passes, mut work) = (0u32, std::time::Duration::ZERO);
        let mut left = h418_standing(dir.path(), &captured);
        assert_eq!(left, count);
        while left > 0 && passes < h418_max_passes() {
            let began = std::time::Instant::now();
            let advanced = maintain(&handler);
            let took = began.elapsed();
            passes += 1;
            work += took;
            let now = h418_standing(dir.path(), &captured);
            if passes <= 3 || now == 0 || passes % 16 == 0 {
                println!(
                    "H418 stopped-delete drain_ms={drain} n={count} m={others} pass={passes} advanced={advanced} pass_ms={} went={} left={now}",
                    took.as_millis(),
                    left - now
                );
            }
            assert!(now < left, "a pass took none of {left} files");
            left = now;
        }
        let paced = work + h418_spacing() * (passes - 1);
        println!(
            "H418 stopped-delete-sum drain_ms={drain} n={count} m={others} capture_s={capture_s:.1} end_s={end_s:.2} passes={passes} left={left} work_s={:.2} mean_pass_ms={:.1} paced_s={:.1}",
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
/// whether a capture that no pass has reached is still read whole. `H418_N` lists the captures in all: the first
/// thousand at most are of [`SESSION`], whose rows the read sample is taken from, and the rest of other sessions.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_expiry_drains_by_the_pass() {
    let drain = h418_drain_ms();
    for count in h418_list("H418_N", &[300]) {
        let first = count.min(H418_SESSION_UNITS);
        let (handler, dir, project, captured, mut capture_s) = h418_store(first, 0).await;
        let began = std::time::Instant::now();
        h418_spread(&handler, &project, "ses_more", count - first).await;
        capture_s += began.elapsed().as_secs_f64();
        let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
        let early = maintain(&handler);
        let later = now_ms() + crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS + 60 * 60 * 1_000;
        let (mut passes, mut work) = (0u32, std::time::Duration::ZERO);
        let mut live = h418_live_captures(dir.path());
        assert_eq!(live, count);
        println!("H418 expiry drain_ms={drain} n={count} pass=0 a_pass_today_advanced={early} live={live} objects={}", h418_objects(dir.path()));
        while live > 0 && passes < h418_max_passes() {
            let began = std::time::Instant::now();
            let advanced = sweep_at(&memory, &store, later);
            let took = began.elapsed();
            passes += 1;
            work += took;
            let now = h418_live_captures(dir.path());
            if passes <= 3 || now == 0 || passes % 64 == 0 || passes == h418_max_passes() {
                let (read, of) = h418_read_sample(&store, &captured);
                println!(
                    "H418 expiry drain_ms={drain} n={count} pass={passes} advanced={advanced} pass_ms={} ended={} live={now} sample_read_whole={read}/{of} objects={}",
                    took.as_millis(),
                    live - now,
                    h418_objects(dir.path())
                );
            }
            assert!(now < live, "a pass ended none of {live} captures");
            live = now;
        }
        let paced = work + h418_spacing() * (passes - 1);
        println!(
            "H418 expiry-sum drain_ms={drain} n={count} capture_s={capture_s:.1} passes={passes} live_left={live} work_s={:.2} mean_pass_ms={:.1} paced_s={:.1}",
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
    let drain = h418_drain_ms();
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
        let (mut bursts, mut quiet_since, mut burst_went) = (0u32, began, 0usize);
        while left > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            let now = h418_standing(dir.path(), &captured);
            if now != left {
                burst_went += left - now;
                left = now;
                quiet_since = std::time::Instant::now();
            }
            // A burst ends where no file went for half a second, or with the last file.
            if burst_went > 0 && (left == 0 || quiet_since.elapsed().as_millis() >= 500) {
                bursts += 1;
                println!(
                    "H418 real-loop drain_ms={drain} n={count} m={others} burst={bursts} ended_at_s={:.1} went={burst_went} left={left}",
                    quiet_since.duration_since(began).as_secs_f64()
                );
                burst_went = 0;
            }
        }
        println!(
            "H418 real-loop-sum drain_ms={drain} n={count} m={others} bursts={bursts} last_file_gone_at_s={:.1}",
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
        let objects = h418_objects(dir.path());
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
/// each of one new message, while a blocking thread makes pass after pass over the expired captures (`H418_N`) with
/// no pause between them. Prints the jobs' times with no pass beside them and beside the drain: count, median, 99th
/// in a hundred and longest.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "h418: a measurement, run by name"]
async fn h418_a_capture_beside_the_drain() {
    let drain = h418_drain_ms();
    for count in h418_list("H418_N", &[2000]) {
        // No consumer is registered here, so the collector keeps every file, as it does on a real clock for the
        // fourteen days behind an expiry: the passes beside the captures end captures and take no file.
        let (handler, dir, project) = capture_handler(capture_config(true), true).await;
        h418_spread(&handler, &project, "ses_more", count).await;
        let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
        let later = now_ms() + crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS + 60 * 60 * 1_000;
        // The same jobs with no pass beside them.
        let mut quiet = Vec::new();
        for index in 0..300 {
            let text = vec![format!("a quiet line {index} of a neighbour")];
            let began = std::time::Instant::now();
            h418_capture(&handler, &project, &format!("ses_quiet_{}", index / 100), index, &text[..]).await;
            quiet.push(began.elapsed().as_secs_f64() * 1000.0);
        }
        // The neighbours' captures are a moment old and stay.
        let backlog = count;
        let drained = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::clone(&drained);
        let root = dir.path().to_path_buf();
        let (pass_memory, pass_store) = (Arc::clone(&memory), Arc::clone(&store));
        let passes = tokio::task::spawn_blocking(move || {
            let began = std::time::Instant::now();
            let mut passes = 0u32;
            // What the neighbours capture meanwhile expires too under this clock, so the drain ends where a pass ends none.
            loop {
                let before = h418_live_captures(&root);
                sweep_at(&pass_memory, &pass_store, later);
                passes += 1;
                if h418_live_captures(&root) >= before {
                    break;
                }
            }
            done.store(true, std::sync::atomic::Ordering::SeqCst);
            (passes, began.elapsed().as_secs_f64())
        });
        let mut beside = Vec::new();
        let mut index = 0;
        while !drained.load(std::sync::atomic::Ordering::SeqCst) {
            let text = vec![format!("a line {index} of a neighbour beside the drain")];
            let began = std::time::Instant::now();
            h418_capture(&handler, &project, &format!("ses_beside_{}", index / 100), index, &text[..]).await;
            beside.push(began.elapsed().as_secs_f64() * 1000.0);
            index += 1;
        }
        let (passes, drain_s) = passes.await.unwrap();
        for (name, times) in [("quiet", &mut quiet), ("beside", &mut beside)] {
            times.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize];
            println!(
                "H418 capture-{name} drain_ms={drain} backlog={backlog} jobs={} median_ms={:.2} p99_ms={:.2} max_ms={:.2} passes={passes} drain_s={drain_s:.2}",
                times.len(),
                at(0.5),
                at(0.99),
                at(1.0)
            );
        }
    }
}

/// Sets both switches of the prototype: the drain of a pass in milliseconds, and whether a collection looks first
/// (0 off, 1 on, 2 as the environment says).
fn h418_set(millis: u64, look_first: u8) {
    crate::memory_reviewer::lifecycle::H418_DRAIN_OVERRIDE_MS
        .store(millis, std::sync::atomic::Ordering::SeqCst);
    kernel::H418_LOOK_FIRST.store(look_first, std::sync::atomic::Ordering::SeqCst);
}

/// One large store for both drains, since filling it takes minutes: `H418_M` live captures of other sessions and
/// `H418_N` of [`SESSION`]. First the stopped delete of [`SESSION`]: `H418_TIP_PASSES` passes as the default branch
/// makes them, then the rest with a drain of `H418_THEN_DRAIN_MS` a pass. Then every capture left is past its thirty
/// days: `H418_TIP_EXPIRY_PASSES` passes as the default branch makes them, then the rest with the same drain.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_a_large_store_drains() {
    let others = h418_list("H418_M", &[2000])[0];
    let count = h418_list("H418_N", &[500])[0];
    let tip_passes = h418_list("H418_TIP_PASSES", &[2])[0] as u32;
    let tip_expiry_passes = h418_list("H418_TIP_EXPIRY_PASSES", &[3])[0] as u32;
    let then = h418_list("H418_THEN_DRAIN_MS", &[2000])[0] as u64;
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
    // While the store is small: the session to delete, and a session whose rows the read sample is taken from.
    let captured = capture_texts(&handler, &project, &made_up(count)).await;
    let sample_texts: Vec<String> = (0..64).map(|index| format!("a sampled line {index}")).collect();
    h418_capture(&handler, &project, "ses_sample", 0, &sample_texts).await;
    let sample = live_for_session(&store, "ses_sample");
    assert_eq!(sample.len(), 64);
    let began = std::time::Instant::now();
    h418_spread(&handler, &project, "ses_live", others).await;
    println!("H418 large filled m={others} n={count} capture_s={:.1} objects={}", began.elapsed().as_secs_f64(), h418_objects(dir.path()));
    consumers_have_passed(&store);

    maintain(&handler);
    for (name, look_first) in [("tip", 0u8), ("look-first", 1), ("tip", 0), ("look-first", 1)] {
        h418_set(0, look_first);
        let mut millis = Vec::new();
        for _ in 0..3 {
            let began = std::time::Instant::now();
            let advanced = maintain(&handler);
            assert!(!advanced, "an idle pass advanced");
            millis.push(began.elapsed().as_secs_f64() * 1000.0);
        }
        millis.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!("H418 large idle-pass {name} m={others} objects={} pass_ms_min={:.1} median={:.1} max={:.1}", h418_objects(dir.path()), millis[0], millis[1], millis[2]);
    }

    let (mut quiet, _) = h418_jobs_beside_passes(&handler, &project, "quiet", 0, 200).await;
    let (median, p99, max) = h418_stats(&mut quiet);
    println!("H418 large job-quiet m={others} jobs={} median_ms={median:.2} p99_ms={p99:.2} max_ms={max:.2}", quiet.len());
    for (name, look_first) in [("tip", 0u8), ("look-first", 1)] {
        h418_set(0, look_first);
        let (mut jobs, passes) = h418_jobs_beside_passes(&handler, &project, name, 3, 0).await;
        let (median, p99, max) = h418_stats(&mut jobs);
        println!("H418 large job-beside-idle-pass {name} m={others} jobs={} median_ms={median:.2} p99_ms={p99:.2} max_ms={max:.2} passes_ms={passes:.0?}", jobs.len());
    }

    end_session_with_no_hand_over(&store, &project);
    for (name, word, bound) in [("tip", 0, tip_passes), ("then", then, u32::MAX)] {
        h418_set(word, u8::from(name == "then"));
        let (mut passes, mut work) = (0u32, std::time::Duration::ZERO);
        let first = h418_standing(dir.path(), &captured);
        let mut left = first;
        while left > 0 && passes < bound {
            let began = std::time::Instant::now();
            maintain(&handler);
            let took = began.elapsed();
            passes += 1;
            work += took;
            let now = h418_standing(dir.path(), &captured);
            println!("H418 large stopped-delete {name} drain_ms={word} m={others} pass={passes} pass_ms={} went={} left={now}", took.as_millis(), left - now);
            assert!(now < left, "a pass took none of {left} files");
            left = now;
        }
        if passes > 0 {
            let paced = work + h418_spacing() * (passes - 1);
            println!(
                "H418 large stopped-delete-sum {name} drain_ms={word} m={others} files={} passes={passes} work_s={:.2} mean_pass_ms={:.1} paced_s={:.1}",
                first - left,
                work.as_secs_f64(),
                work.as_secs_f64() * 1000.0 / f64::from(passes),
                paced.as_secs_f64()
            );
        }
    }

    // From here on no consumer stands, so the collector keeps every file, as it does on a real clock for the
    // fourteen days behind an expiry. A consumer ends at the tip alone.
    let tip = store.tip().unwrap();
    store.acknowledge_outbox("passed", tip, 1).unwrap();
    store
        .commit(kernel_route_fixtures::intent("h418-consumer-gone"), |envelope| {
            envelope.deregister_outbox_consumer("passed", 1)?;
            Ok(String::new())
        })
        .unwrap();
    let later = now_ms() + crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS + 60 * 60 * 1_000;
    for (name, word, bound) in [("tip", 0, tip_expiry_passes), ("then", then, u32::MAX)] {
        h418_set(word, u8::from(name == "then"));
        let (mut passes, mut work) = (0u32, std::time::Duration::ZERO);
        let first = h418_live_captures(dir.path());
        let mut live = first;
        while live > 0 && passes < bound {
            let began = std::time::Instant::now();
            sweep_at(&memory, &store, later);
            let took = began.elapsed();
            passes += 1;
            work += took;
            let now = h418_live_captures(dir.path());
            let (read, of) = h418_read_sample(&store, &sample);
            println!(
                "H418 large expiry {name} drain_ms={word} pass={passes} pass_ms={} ended={} live={now} sample_read_whole={read}/{of} objects={}",
                took.as_millis(),
                live - now,
                h418_objects(dir.path())
            );
            assert!(now < live, "a pass ended none of {live} captures");
            live = now;
        }
        if passes > 0 {
            let paced = work + h418_spacing() * (passes - 1);
            println!(
                "H418 large expiry-sum {name} drain_ms={word} captures={} passes={passes} live_left={live} work_s={:.2} mean_pass_ms={:.1} paced_s={:.1}",
                first - live,
                work.as_secs_f64(),
                work.as_secs_f64() * 1000.0 / f64::from(passes),
                paced.as_secs_f64()
            );
        }
    }
    h418_set(u64::MAX, 2);
}

/// The median, the 99th in a hundred and the longest of `times`.
fn h418_stats(times: &mut [f64]) -> (f64, f64, f64) {
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize];
    (at(0.5), at(0.99), at(1.0))
}

/// Capture jobs of one new message each on this task while a blocking thread makes `passes` passes with no pause
/// between them, or `jobs` such jobs alone where `passes` is 0. Returns the jobs' times and the passes', in
/// milliseconds.
async fn h418_jobs_beside_passes(
    handler: &Handler,
    project: &Path,
    tag: &str,
    passes: usize,
    jobs: usize,
) -> (Vec<f64>, Vec<f64>) {
    let (memory, store) = (handler.store().unwrap(), kernel_store(handler));
    let done = Arc::new(std::sync::atomic::AtomicBool::new(passes == 0));
    let flag = Arc::clone(&done);
    let worker = tokio::task::spawn_blocking(move || {
        let mut times = Vec::new();
        for _ in 0..passes {
            let began = std::time::Instant::now();
            sweep(&memory, &store);
            times.push(began.elapsed().as_secs_f64() * 1000.0);
        }
        flag.store(true, std::sync::atomic::Ordering::SeqCst);
        times
    });
    let mut times = Vec::new();
    let mut index = 0;
    while !done.load(std::sync::atomic::Ordering::SeqCst) || index < jobs {
        let text = vec![format!("a line {index} of {tag} beside a pass")];
        let began = std::time::Instant::now();
        h418_capture(handler, project, &format!("ses_{tag}_{}", index / 100), index, &text).await;
        times.push(began.elapsed().as_secs_f64() * 1000.0);
        index += 1;
    }
    (times, worker.await.unwrap())
}

/// What a capture of one message waits beside a pass that has nothing to do, by the live captures in the store
/// (`H418_M`): the jobs alone, then beside three passes as the default branch makes them, then beside three passes
/// whose collection looks first.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "h418: a measurement, run by name"]
async fn h418_a_capture_beside_an_idle_pass() {
    for others in h418_list("H418_M", &[2000]) {
        let (handler, dir, project, _captured, _) = h418_store(1, others).await;
        maintain(&handler);
        let (mut quiet, _) = h418_jobs_beside_passes(&handler, &project, "quiet", 0, 200).await;
        let (median, p99, max) = h418_stats(&mut quiet);
        println!("H418 job-quiet m={others} objects={} jobs={} median_ms={median:.2} p99_ms={p99:.2} max_ms={max:.2}", h418_objects(dir.path()), quiet.len());
        for (name, look_first) in [("tip", 0u8), ("look-first", 1)] {
            h418_set(0, look_first);
            let (mut jobs, passes) = h418_jobs_beside_passes(&handler, &project, name, 3, 0).await;
            let (median, p99, max) = h418_stats(&mut jobs);
            println!("H418 job-beside-idle-pass {name} m={others} jobs={} median_ms={median:.2} p99_ms={p99:.2} max_ms={max:.2} passes_ms={passes:.0?}", jobs.len());
        }
        h418_set(u64::MAX, 2);
    }
}

/// The median of three timings of `step`, in milliseconds.
fn h418_median_ms(mut step: impl FnMut()) -> f64 {
    let mut times = Vec::new();
    for _ in 0..3 {
        let began = std::time::Instant::now();
        step();
        times.push(began.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    times[1]
}

/// Where an idle pass's time goes, while every capture is live and once every capture has ended and its file stands in
/// its grace: the whole pass, the Kernel's staging maintenance with the collector alone, and the listing of captures
/// behind their last citation alone, as the default branch makes them and with a collection that looks first.
/// `H418_M` lists the captures. No consumer is registered, so the collector keeps every file.
#[tokio::test]
#[ignore = "h418: a measurement, run by name"]
async fn h418_a_pass_by_its_steps() {
    for others in h418_list("H418_M", &[2000]) {
        let (handler, dir, project) = capture_handler(capture_config(true), true).await;
        h418_spread(&handler, &project, "ses_more", others).await;
        let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
        let later = now_ms() + crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS + 60 * 60 * 1_000;
        let page = NonZeroUsize::new(kernel::MAX_EXPIRED_CAPTURES_PER_CALL).unwrap();
        for state in ["live", "ended"] {
            let at = if state == "live" { now_ms() } else { later };
            if state == "ended" {
                h418_set(2000, 1);
                while h418_live_captures(dir.path()) > 0 {
                    sweep_at(&memory, &store, later);
                }
            }
            for (name, look_first) in [("tip", 0u8), ("look-first", 1)] {
                h418_set(0, look_first);
                sweep_at(&memory, &store, at);
                let pass = h418_median_ms(|| {
                    sweep_at(&memory, &store, at);
                });
                let maintenance = h418_median_ms(|| {
                    store.run_staging_maintenance(at).unwrap();
                });
                let listing = h418_median_ms(|| {
                    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
                    let listed = store.preview(until, |preview| {
                        preview.captures_past_their_last_citation(at, page)
                    });
                    listed.unwrap();
                });
                println!(
                    "H418 pass-steps {state} {name} captures={others} objects={} live={} pass_ms={pass:.1} staging_maintenance_ms={maintenance:.1} citation_listing_ms={listing:.1}",
                    h418_objects(dir.path()),
                    h418_live_captures(dir.path())
                );
            }
        }
        h418_set(u64::MAX, 2);
    }
}
