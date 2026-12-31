//! The bounds census of an outside seat (h413, explore/system, statement O2.3): what a tenant who used nothing is
//! answered once another tenant has used a count that the two share.
//!
//! The tests print what the daemon answers and assert little: `cargo test -p daemon --all-features --locked --lib
//! bounds_census -- --nocapture --test-threads 1` prints one `BOUND` line a step. A line holds the bound, the step,
//! who asked on which route, and the answer's first bytes.
//!
//! The routes of every site: 7 is the session's own (the first root, with the session's lineage), 8 stands at a second
//! root under the same session id, 9 at the first root as another person, 12 at a third root under a session id of its
//! own (the control: a tenant that shares no name with the first).

use super::*;

/// Page `index` of `total` of a series named `id`. The last page carries the scalars of `full`; each page carries the
/// messages it is handed.
fn page(full: &Value, messages: Value, id: &str, index: usize, total: usize) -> Value {
    let last = index + 1 == total;
    let mut page = if last {
        full.clone()
    } else {
        json!({ "method": "transform", "session_id": full["session_id"] })
    };
    page["messages"] = messages;
    page["transform_page_id"] = json!(id);
    page["transform_generation"] = json!(0);
    page["transform_page_index"] = json!(index);
    page["transform_page_total"] = json!(total);
    page["transform_page_complete"] = json!(last);
    page["transform_page_digest"] = json!(transform_page_content_digest(&page));
    page
}

fn bind_under(handler: &Handler, channel: u16, root: &Path, session: &str, person: Option<&str>) {
    let mut binding = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, session);
    binding.principal = person.map(str::to_owned);
    handler.bind_route(test_route(channel), binding);
}

fn shown(answer: &str) -> String {
    answer
        .chars()
        .take(170)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

async fn said(handler: &Handler, channel: u16, request: Value) -> String {
    tokio::time::timeout(
        Duration::from_secs(60),
        answer_on(handler, channel, request),
    )
    .await
    .expect("an answer within a minute")
}

/// A transform body as a plugin sends it, paged or whole, with no test client between: the answer or the error's words.
async fn passed(handler: &Handler, channel: u16, request: Value) -> String {
    let outcome = tokio::time::timeout(
        Duration::from_secs(60),
        handler.handle_transform_for_test(test_route(channel), request),
    )
    .await
    .expect("an answer within a minute");
    match outcome {
        PreparedOutcome::Response(bytes) => String::from_utf8(bytes.to_vec()).unwrap(),
        PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
        other => panic!("unexpected handler outcome: {other:?}"),
    }
}

fn out(bound: &str, step: &str, answer: &str) {
    println!("BOUND\t{bound}\t{step}\t{}", shown(answer));
}

fn pass_of(session: &str, mid: &str, ordinal: u64, text: &str) -> Value {
    let mut pass = request(vec![ck(mid, ordinal, text)]);
    pass["session_id"] = json!(session);
    pass
}

/// The site of the page runs: `owner` names the person of route 7, or nobody.
async fn page_site(
    owner: Option<&str>,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, [PathBuf; 3]) {
    let (handler, store, dir, first) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let second = dir.path().join("other-project");
    let third = dir.path().join("third-project");
    std::fs::create_dir_all(&second).unwrap();
    std::fs::create_dir_all(&third).unwrap();
    bind_under(&handler, 7, &first, "ses", owner);
    let made = said(&handler, 7, pass_of("ses", "m1", 1, "a")).await;
    assert!(made.contains("\"committed\":true"), "{made}");
    bind_under(&handler, 8, &second, "ses", None);
    bind_under(&handler, 9, &first, "ses", Some("bob"));
    bind_under(&handler, 12, &third, "quiet", None);
    (handler, store, dir, [first, second, third])
}

/// One collector a session id: a route of another root, or of another person at the same root, stages a first page under
/// the session's id with no lineage question, and the session's own unpaged pass is refused while it stands.
async fn a_parked_first_page(owner: Option<&str>, foreign: u16, who: &str) {
    let bound = format!("page-collector/{who}");
    let (handler, _store, _dir, _roots) = page_site(owner).await;
    let start = Instant::now();
    *handler.collector_now.lock().unwrap() = Some(start);
    let theirs = pass_of("ses", "x1", 1, "another conversation");
    out(
        &bound,
        "0 the foreign route's own unpaged pass",
        &passed(&handler, foreign, theirs.clone()).await,
    );
    out(
        &bound,
        "1 the owner's unpaged pass, nothing parked",
        &passed(&handler, 7, pass_of("ses", "m2", 2, "b")).await,
    );
    let first = page(&theirs, theirs["messages"].clone(), "theirs", 0, 3);
    out(
        &bound,
        "2 the foreign route's page 0 of 3",
        &passed(&handler, foreign, first).await,
    );
    {
        let pages = handler.transform_pages.lock().unwrap();
        println!(
            "BOUND\t{bound}\t2a the coordinator\tpending_transform_count={} total_staged_bytes={}",
            pages.pending_transform_count, pages.total_staged_bytes
        );
    }
    out(
        &bound,
        "3 the owner's unpaged pass behind it",
        &passed(&handler, 7, pass_of("ses", "m3", 3, "c")).await,
    );
    out(
        &bound,
        "3a the control's unpaged pass (another session id)",
        &passed(&handler, 12, pass_of("quiet", "q1", 1, "q")).await,
    );
    *handler.collector_now.lock().unwrap() = Some(start + Duration::from_secs(9 * 60 + 59));
    out(
        &bound,
        "4 the owner's unpaged pass 9 min 59 s later",
        &passed(&handler, 7, pass_of("ses", "m3", 3, "c")).await,
    );
    let second = page(&theirs, json!([]), "theirs", 1, 3);
    out(
        &bound,
        "5 the foreign route's page 1 of 3, at 9 min 59 s",
        &passed(&handler, foreign, second).await,
    );
    *handler.collector_now.lock().unwrap() = Some(start + Duration::from_secs(19 * 60 + 58));
    out(
        &bound,
        "6 the owner's unpaged pass 19 min 58 s after the first page",
        &passed(&handler, 7, pass_of("ses", "m3", 3, "c")).await,
    );
    *handler.collector_now.lock().unwrap() = Some(start + Duration::from_secs(20 * 60));
    out(
        &bound,
        "7 the owner's unpaged pass 20 min after the first page",
        &passed(&handler, 7, pass_of("ses", "m3", 3, "c")).await,
    );
    let last = page(&theirs, json!([]), "theirs2", 0, 1);
    out(
        &bound,
        "8 the foreign route's whole series of one page",
        &passed(&handler, foreign, last).await,
    );
}

#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_second_roots_first_page_parks_the_owners_passes() {
    a_parked_first_page(None, 8, "second root, no names").await;
}

#[tokio::test(flavor = "current_thread")]
async fn bounds_census_another_persons_first_page_parks_the_owners_passes() {
    a_parked_first_page(Some("alice"), 9, "same root, another person").await;
}

/// The count of series that stand at once is one for the data root: 64 sessions of one tenant that each hold a first
/// page refuse the first page of a session that used nothing, and its unpaged pass goes on.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_sixty_four_parked_series_refuse_the_next_sessions_first_page() {
    let bound = "page-collector/64 series a data root";
    let (handler, _store, dir, _roots) = page_site(None).await;
    let loud = dir.path().join("loud-project");
    std::fs::create_dir_all(&loud).unwrap();
    let quiet = pass_of("quiet", "q1", 1, "q");
    let mine = page(&quiet, quiet["messages"].clone(), "mine", 0, 2);
    for index in 0..TRANSFORM_PAGE_MAX_PENDING as u16 {
        let session = format!("loud-{index}");
        bind_under(&handler, 100 + index, &loud, &session, None);
        let pass = pass_of(&session, "l1", 1, "loud");
        let first = page(&pass, pass["messages"].clone(), "series", 0, 2);
        let answer = passed(&handler, 100 + index, first).await;
        if index == 0 || index + 1 == TRANSFORM_PAGE_MAX_PENDING as u16 {
            out(
                bound,
                &format!("1 the loud tenant's session {index}: page 0 of 2"),
                &answer,
            );
        }
        assert!(answer.contains("\"staged\":true"), "{answer}");
    }
    {
        let pages = handler.transform_pages.lock().unwrap();
        println!(
            "BOUND\t{bound}\t2 the coordinator\tpending_transform_count={} total_staged_bytes={}",
            pages.pending_transform_count, pages.total_staged_bytes
        );
    }
    out(
        bound,
        "3 the quiet tenant's page 0 of 2 (another root, another id)",
        &passed(&handler, 12, mine.clone()).await,
    );
    out(
        bound,
        "4 the quiet tenant's unpaged pass",
        &passed(&handler, 12, quiet).await,
    );
    let own = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]);
    let halves = own["messages"].as_array().unwrap().clone();
    out(
        bound,
        "5 the first root's session: page 0 of 2",
        &passed(&handler, 7, page(&own, json!([halves[0]]), "own", 0, 2)).await,
    );
}

/// One series may hold the whole of the bytes that every session's pages share.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_one_series_takes_the_staged_bytes_of_every_session() {
    let bound = "page-collector/128 MiB of pages a data root";
    let (handler, _store, dir, _roots) = page_site(None).await;
    let loud = dir.path().join("loud-project");
    std::fs::create_dir_all(&loud).unwrap();
    bind_under(&handler, 100, &loud, "loud", None);
    let filler = "x".repeat(500 * 1024);
    let pass = pass_of("loud", "l1", 1, &filler);
    let (mut staged, mut last) = (0usize, String::new());
    for index in 0..400 {
        let next = page(&pass, pass["messages"].clone(), "big", index, 400);
        last = passed(&handler, 100, next).await;
        if !last.contains("\"staged\":true") {
            break;
        }
        staged += 1;
    }
    let (count, bytes) = {
        let pages = handler.transform_pages.lock().unwrap();
        (pages.pending_transform_count, pages.total_staged_bytes)
    };
    println!(
        "BOUND\t{bound}\t1 the loud session's series\tpages staged={staged} pending_transform_count={count} total_staged_bytes={bytes}"
    );
    out(bound, "2 the loud session's next page", &last);
    {
        let pages = handler.transform_pages.lock().unwrap();
        println!(
            "BOUND\t{bound}\t2a the coordinator behind the refusal\tpending_transform_count={} total_staged_bytes={}",
            pages.pending_transform_count, pages.total_staged_bytes
        );
    }
}

/// The same, with the series stopped one page short of the bound: what a session that used nothing is answered.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_long_series_refuses_the_next_sessions_first_page() {
    let bound = "page-collector/128 MiB of pages a data root";
    let (handler, _store, dir, _roots) = page_site(None).await;
    let loud = dir.path().join("loud-project");
    std::fs::create_dir_all(&loud).unwrap();
    bind_under(&handler, 100, &loud, "loud", None);
    let filler = "x".repeat(500 * 1024);
    let pass = pass_of("loud", "l1", 1, &filler);
    let one = serde_json::to_vec(&page(&pass, pass["messages"].clone(), "big", 0, 400))
        .unwrap()
        .len();
    let fit = TRANSFORM_PAGE_MAX_STAGED_BYTES / one;
    for index in 0..fit {
        let next = page(&pass, pass["messages"].clone(), "big", index, 400);
        let answer = passed(&handler, 100, next).await;
        assert!(answer.contains("\"staged\":true"), "{index}: {answer}");
    }
    let (count, bytes) = {
        let pages = handler.transform_pages.lock().unwrap();
        (pages.pending_transform_count, pages.total_staged_bytes)
    };
    println!(
        "BOUND\t{bound}\t3 the loud session's series, one page short\tpages staged={fit} of {one} bytes each, pending_transform_count={count} total_staged_bytes={bytes}"
    );
    let quiet = pass_of("quiet", "q1", 1, &filler);
    out(
        bound,
        "4 the quiet tenant's page 0 of 2, of the same size",
        &passed(
            &handler,
            12,
            page(&quiet, quiet["messages"].clone(), "mine", 0, 2),
        )
        .await,
    );
    let small = pass_of("quiet", "q1", 1, "q");
    out(
        bound,
        "5 the quiet tenant's page 0 of 2, of one short message",
        &passed(
            &handler,
            12,
            page(&small, small["messages"].clone(), "mine", 0, 2),
        )
        .await,
    );
    out(
        bound,
        "6 the quiet tenant's unpaged pass",
        &passed(&handler, 12, small).await,
    );
}

/// Sixteen passes at once for the data root: with the sixteen places taken, a session that used nothing is refused.
/// The places are taken here by their permits and by no pass: what holds a place for how long is not measured.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_sixteen_passes_at_once_for_the_data_root() {
    let bound = "transform admission/16 passes a data root";
    let (handler, _store, _dir, _roots) = page_site(None).await;
    let quiet = pass_of("quiet", "q1", 1, "q");
    out(
        bound,
        "1 the quiet tenant's pass, no place taken",
        &passed(&handler, 12, quiet.clone()).await,
    );
    let taken: Vec<_> = (0..crate::transform_unit::TRANSFORM_ADMISSION_PERMITS)
        .map(|_| {
            Arc::clone(&handler.transform_admission)
                .try_acquire_owned()
                .unwrap()
        })
        .collect();
    println!("BOUND\t{bound}\t2 places taken\t{}", taken.len());
    let mut next = pass_of("quiet", "q2", 2, "r");
    next["messages"] = json!([ck("q1", 1, "q"), ck("q2", 2, "r")]);
    out(
        bound,
        "3 the quiet tenant's pass",
        &passed(&handler, 12, next.clone()).await,
    );
    drop(taken);
    out(
        bound,
        "4 the quiet tenant's pass, the places free again",
        &passed(&handler, 12, next).await,
    );
}

/// A first page of a foreign route against a series that the owner has under way, and the owner's first page against
/// a series that the foreign route has parked. Each attempt of the owner has an id of its own and a longer window.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_foreign_first_page_and_the_owners_series() {
    let bound = "page-collector/owner's series";
    let (handler, _store, _dir, _roots) = page_site(None).await;
    let own = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]);
    let halves = own["messages"].as_array().unwrap().clone();
    let theirs = pass_of("ses", "x1", 1, "another conversation");
    let foreign = page(&theirs, theirs["messages"].clone(), "theirs", 0, 2);
    out(
        bound,
        "1 the owner's page 0 of 2, series own-1",
        &passed(&handler, 7, page(&own, json!([halves[0]]), "own-1", 0, 2)).await,
    );
    out(
        bound,
        "2 the second root's page 0 of 2",
        &passed(&handler, 8, foreign.clone()).await,
    );
    out(
        bound,
        "3 the owner's page 1 of 2, series own-1",
        &passed(&handler, 7, page(&own, json!([halves[1]]), "own-1", 1, 2)).await,
    );
    out(
        bound,
        "4 the second root's page 0 of 2, sent again",
        &passed(&handler, 8, foreign).await,
    );
    let longer = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b"), ck("m3", 3, "c")]);
    let thirds = longer["messages"].as_array().unwrap().clone();
    out(
        bound,
        "5 the owner's page 0 of 2, series own-2",
        &passed(
            &handler,
            7,
            page(&longer, json!([thirds[0], thirds[1]]), "own-2", 0, 2),
        )
        .await,
    );
    out(
        bound,
        "6 the owner's page 1 of 2, series own-2",
        &passed(
            &handler,
            7,
            page(&longer, json!([thirds[2]]), "own-2", 1, 2),
        )
        .await,
    );
    let logs = handler.transform_page_discard_logs.lock().unwrap().clone();
    println!("BOUND\t{bound}\t7 the daemon's lines of ended series\t{logs:?}");
}

/// Held by the prototype alone: a series of a route that another reader is bound through holds back no pass and ends no
/// series of the session's own route, and that route is still given nothing. The default branch at `408858314f` answers
/// the second step with `authority_transform_page_in_progress` and the fourth with
/// `authority_transform_page_attempt_mismatch`; the expected answers are what the statement asks, that the session's
/// owner is served as if the other reader had sent nothing.
#[tokio::test(flavor = "current_thread")]
async fn a_series_of_another_reader_takes_no_pass_from_the_sessions_own_route() {
    for (owner, foreign) in [(None, 8), (Some("alice"), 9)] {
        let (handler, _store, _dir, _roots) = page_site(owner).await;
        let theirs = pass_of("ses", "x1", 1, "another conversation");
        let parked = page(&theirs, theirs["messages"].clone(), "theirs", 0, 2);
        let staged = passed(&handler, foreign, parked.clone()).await;
        assert!(staged.contains("\"staged\":true"), "{staged}");
        let own = passed(&handler, 7, pass_of("ses", "m2", 2, "b")).await;
        assert!(
            own.contains("\"committed\":true"),
            "the owner's pass behind a parked page: {own}"
        );

        let longer = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b"), ck("m3", 3, "c")]);
        let parts = longer["messages"].as_array().unwrap().clone();
        let first = passed(
            &handler,
            7,
            page(&longer, json!([parts[0], parts[1]]), "own", 0, 2),
        )
        .await;
        assert!(first.contains("\"staged\":true"), "{first}");
        let refused = passed(&handler, foreign, parked).await;
        assert!(
            refused.starts_with("authority_transform_page_attempt_mismatch"),
            "{refused}"
        );
        let last = passed(&handler, 7, page(&longer, json!([parts[2]]), "own", 1, 2)).await;
        assert!(
            last.contains("\"committed\":true"),
            "the owner's series behind a foreign first page: {last}"
        );

        let whole = passed(
            &handler,
            foreign,
            page(&theirs, theirs["messages"].clone(), "theirs-2", 0, 1),
        )
        .await;
        assert_eq!(
            whole,
            "session_unresolved: this session is not open on this route; start a new session."
        );
    }
}

/// Capture's two bounds, which the wire document writes out: 1,024 waiting sources a reader inside 8,192 for the data
/// root. Eight readers at one root fill the total, and a ninth reader, and a route of another root, are refused.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_eight_full_readers_refuse_a_ninth() {
    let bound = "capture queue/1,024 a reader inside 8,192 a data root";
    let (handler, store, dir, first) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    let named = |root: &Path, person: Option<&str>, session: &str| SessionBinding {
        principal: person.map(str::to_owned),
        session: session.to_owned(),
        ..capture_binding(root, "pi")
    };
    let batch = |session: &str, from: usize, count: usize| {
        let messages: Vec<Value> = (from..from + count)
            .map(|n| json!({ "id": format!("u{n}"), "role": "user", "text": format!("Always run suite number {n} of {session} before a release.") }))
            .collect();
        json!({ "method": "memory.capture", "session_id": session, "messages": messages })
    };
    let status =
        |session: &str| json!({ "method": "memory.capture.status", "session_id": session });
    let per_reader = memory_store::memory_capture::MAX_PENDING_CAPTURE_PER_PROJECT as usize;
    for reader in 0..8u16 {
        let (person, session) = (format!("p{reader}"), format!("s-{reader}"));
        handler.bind_route(
            test_route(20 + reader),
            named(&first, Some(&person), &session),
        );
        let mut last = String::new();
        for from in (0..per_reader).step_by(32) {
            last = said(&handler, 20 + reader, batch(&session, from, 32)).await;
            assert!(
                last.contains("\"state\":\"accepted\""),
                "{reader} {from}: {last}"
            );
        }
        if reader == 0 || reader == 7 {
            out(
                bound,
                &format!("1 reader p{reader}: the last of 32 requests of 32 messages"),
                &last,
            );
            out(
                bound,
                &format!("1a reader p{reader}: one message more"),
                &said(&handler, 20 + reader, batch(&session, per_reader, 1)).await,
            );
            out(
                bound,
                &format!("1b reader p{reader}: status"),
                &said(&handler, 20 + reader, status(&session)).await,
            );
        }
    }
    handler.bind_route(test_route(40), named(&first, Some("p8"), "s-8"));
    handler.bind_route(test_route(41), named(&other, None, "s-9"));
    out(
        bound,
        "2 a ninth reader at the same root: one message",
        &said(&handler, 40, batch("s-8", 0, 1)).await,
    );
    out(
        bound,
        "2a the ninth reader: status",
        &said(&handler, 40, status("s-8")).await,
    );
    out(
        bound,
        "3 a route of another root, no name: one message",
        &said(&handler, 41, batch("s-9", 0, 1)).await,
    );
    let rows: i64 = store
        .with_conn_for_test(|conn| conn.query_row("SELECT COUNT(*) FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL", [], |row| row.get(0)))
        .unwrap();
    println!("BOUND\t{bound}\t4 waiting rows of memory_capture_jobs\t{rows}");
}

/// The other collector of the two: a seed batch asks the lineage rule ahead of its decode, so a route of a second root,
/// or of another person, stages nothing under the session's id, and the owner's pending seed stands.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_foreign_seed_batch_is_refused_ahead_of_the_collector() {
    for (owner, foreign, who) in [
        (None, 8, "second root, no names"),
        (Some("alice"), 9, "same root, another person"),
    ] {
        let bound = format!("seed-collector/{who}");
        let (handler, _store, _dir, _roots) = page_site(owner).await;
        let pending = |handler: &Handler| {
            let seeds = handler.state_sync_seeds.lock().unwrap();
            format!(
                "sessions={} total_staged_bytes={}",
                seeds.sessions.len(),
                seeds.total_staged_bytes
            )
        };
        out(
            &bound,
            "1 the owner's seed batch 0 of 2",
            &said(&handler, 7, seed_batch(0, 2, 0, 0)).await,
        );
        println!("BOUND\t{bound}\t1a the collector\t{}", pending(&handler));
        let mut theirs = seed_batch(0, 2, 0, 0);
        theirs["seed_id"] = json!("seed-theirs");
        out(
            &bound,
            "2 the foreign route's seed batch 0 of 2, a seed id of its own",
            &said(&handler, foreign, theirs).await,
        );
        println!("BOUND\t{bound}\t2a the collector\t{}", pending(&handler));
        out(
            &bound,
            "3 the owner's seed batch 1 of 2",
            &said(&handler, 7, seed_batch(1, 2, 0, 0)).await,
        );
    }
}

/// The gate's record of deleted sessions names four projects an id, and a project with no person. `roots` projects
/// make a session `ses`, each behind the delete of the one before, and delete it; then one more project, or the
/// `next` person at the last project, makes `ses` anew and hands in a typed rule.
async fn a_session_id_made_anew(roots: usize, next: Option<&str>) {
    let bound = format!(
        "deleted-session record/{roots} deletes, then {}",
        next.map_or("a further project".to_owned(), |person| format!(
            "{person} at the last project"
        ))
    );
    let (handler, store, dir, _first) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let named = |root: &Path, person: Option<&str>| SessionBinding {
        principal: person.map(str::to_owned),
        ..capture_binding(root, "pi")
    };
    let capture = |id: &str, text: &str| json!({ "method": "memory.capture", "session_id": "ses", "messages": [{ "id": id, "role": "user", "text": text }] });
    let status = json!({ "method": "memory.capture.status", "session_id": "ses" });
    let mut last_root = dir.path().join("project");
    for index in 0..roots {
        let root = dir.path().join(format!("project-{index}"));
        std::fs::create_dir_all(&root).unwrap();
        let owner = next.map(|_| "alice");
        handler.bind_route(test_route(50 + index as u16), named(&root, owner));
        let made = said(&handler, 50 + index as u16, pass_of("ses", "m1", 1, "a")).await;
        assert!(made.contains("\"committed\":true"), "{index}: {made}");
        let kept = said(
            &handler,
            50 + index as u16,
            capture("u1", &format!("Always tag release {index} in June.")),
        )
        .await;
        let deleted = said(&handler, 50 + index as u16, delete_ses()).await;
        if index + 1 == roots {
            out(
                &bound,
                &format!("1 project {index}: a typed rule, ahead of its delete"),
                &kept,
            );
            out(
                &bound,
                &format!("2 project {index}: session.delete"),
                &deleted,
            );
        }
        handler.unbind_route(test_route(50 + index as u16));
        last_root = root;
    }
    let further = dir.path().join("project-further");
    std::fs::create_dir_all(&further).unwrap();
    let (root, person) = match next {
        Some(person) => (last_root, Some(person)),
        None => (further, None),
    };
    handler.bind_route(test_route(90), named(&root, person));
    out(
        &bound,
        "3 the next holder's first pass under the id",
        &said(&handler, 90, pass_of("ses", "n1", 1, "n")).await,
    );
    out(
        &bound,
        "4 the next holder's typed rule",
        &said(
            &handler,
            90,
            capture("u9", "Always run the heron suite before a release."),
        )
        .await,
    );
    out(
        &bound,
        "5 the next holder's status",
        &said(&handler, 90, status).await,
    );
    let rows: Vec<String> = store
        .with_conn_for_test(|conn| {
            conn.prepare("SELECT message_id, abandoned_at_ms IS NOT NULL FROM memory_capture_jobs ORDER BY rowid")?
                .query_map([], |row| Ok(format!("{}|{}", row.get::<_, String>(0)?, row.get::<_, bool>(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap();
    println!("BOUND\t{bound}\t6 rows of memory_capture_jobs (message|abandoned)\t{rows:?}");
}

#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_session_id_deleted_in_four_projects_and_made_anew_in_a_fifth() {
    a_session_id_made_anew(4, None).await;
}

#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_session_id_deleted_in_five_projects_and_made_anew_in_a_sixth() {
    a_session_id_made_anew(5, None).await;
}

#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_session_id_deleted_by_one_person_and_made_anew_by_another() {
    a_session_id_made_anew(1, Some("bob")).await;
}

/// A whole series of one page of a foreign route stands as applying while its lineage question waits for the store. The
/// store's one blocking thread is held here by a job of the test, as a slow volume holds it. The owner's unpaged pass
/// is polled meanwhile: an answer at once is a refusal, and no answer is a pass that waits for the store as every pass
/// does. Gives the collector's counts while the series stands, the owner's early answer, the foreign series' answer and
/// the owner's answer once the store answers.
fn a_series_that_applies(
    owner: Option<&str>,
    foreign_route: u16,
) -> (String, Option<String>, String, String) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    runtime.block_on(async {
        let (handler, _store, _dir, _roots) = page_site(owner).await;
        // What the site's own pass left to the store has ended, so that nothing of it waits behind the held thread.
        handler.use_outcome_writes.settled().await;
        handler.after_pass_jobs.settled().await;
        let (release, held) = std::sync::mpsc::channel::<()>();
        let holder = tokio::task::spawn_blocking(move || {
            let _ = held.recv();
        });
        let theirs = pass_of("ses", "x1", 1, "another conversation");
        let whole = page(&theirs, theirs["messages"].clone(), "theirs", 0, 1);
        let mut foreign = Box::pin(passed(&handler, foreign_route, whole));
        let mut own = Box::pin(passed(&handler, 7, pass_of("ses", "m2", 2, "b")));
        let mut early = None;
        for round in 0..200 {
            let ended = std::future::poll_fn(|cx| {
                std::task::Poll::Ready(foreign.as_mut().poll(cx).is_ready())
            })
            .await;
            assert!(!ended, "the foreign series ended ahead of its question");
            if round >= 100 && early.is_none() {
                early = std::future::poll_fn(|cx| {
                    std::task::Poll::Ready(match own.as_mut().poll(cx) {
                        std::task::Poll::Ready(answer) => Some(answer),
                        std::task::Poll::Pending => None,
                    })
                })
                .await;
            }
            tokio::task::yield_now().await;
        }
        let standing = {
            let pages = handler.transform_pages.lock().unwrap();
            format!(
                "pending_transform_count={} total_staged_bytes={}",
                pages.pending_transform_count, pages.total_staged_bytes
            )
        };
        release.send(()).unwrap();
        holder.await.unwrap();
        // Both are driven together: a pass that waits can hold what the other one's end waits for.
        let waited = early.is_none();
        let (theirs, late) = tokio::join!(&mut foreign, async {
            if waited { Some((&mut own).await) } else { None }
        });
        let after = match late {
            Some(answer) => answer,
            None => passed(&handler, 7, pass_of("ses", "m2", 2, "b")).await,
        };
        (standing, early, theirs, after)
    })
}

#[test]
fn bounds_census_a_foreign_series_of_one_page_and_the_owners_pass_while_its_question_waits() {
    for (owner, foreign, who) in [
        (None, 8, "second root, no names"),
        (Some("alice"), 9, "same root, another person"),
    ] {
        let bound = format!("page-collector/applying behind the lineage question, {who}");
        let (standing, early, theirs, after) = a_series_that_applies(owner, foreign);
        println!("BOUND\t{bound}\t1 the foreign series of one page, polled 200 times\t{standing}");
        out(
            &bound,
            "2 the owner's unpaged pass meanwhile",
            early
                .as_deref()
                .unwrap_or("no answer in 100 polls: it waits for the store"),
        );
        out(
            &bound,
            "3 the foreign series, once the store answers",
            &theirs,
        );
        out(
            &bound,
            "4 the owner's unpaged pass, once the store answers",
            &after,
        );
    }
}

/// Held by the prototype alone: a series that applies for a route of another reader holds no pass of the session's own
/// route back. The default branch at `408858314f` answers the owner's pass at once with
/// `authority_transform_page_in_progress`; the expected answers are what the statement asks, that the owner is served
/// as if the other reader had sent nothing: no refusal while the store is held, and a committed pass behind it.
#[test]
fn a_series_that_applies_for_another_reader_holds_no_pass_of_the_sessions_own_route_back() {
    for (owner, foreign) in [(None, 8), (Some("alice"), 9)] {
        let (_, early, theirs, after) = a_series_that_applies(owner, foreign);
        assert_eq!(
            early, None,
            "the owner's pass while a foreign series applies"
        );
        assert_eq!(
            theirs,
            "session_unresolved: this session is not open on this route; start a new session."
        );
        assert!(after.contains("\"committed\":true"), "{after}");
    }
}

/// Two routes that the lineage rule both serves, under two readers: the session was made by a route that names nobody,
/// and a route at the same root names a person. Her series stands, and the other route sends an unpaged pass.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_two_served_routes_of_two_readers_and_a_series_between_them() {
    let bound = "page-collector/two served routes of two readers";
    let (handler, _store, _dir, _roots) = page_site(None).await;
    out(
        bound,
        "1 bob's unpaged pass on the session that names nobody",
        &passed(
            &handler,
            9,
            request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]),
        )
        .await,
    );
    let longer = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b"), ck("m3", 3, "c")]);
    let parts = longer["messages"].as_array().unwrap().clone();
    out(
        bound,
        "2 bob's page 0 of 2",
        &passed(
            &handler,
            9,
            page(&longer, json!([parts[0], parts[1]]), "hers", 0, 2),
        )
        .await,
    );
    out(
        bound,
        "3 the no-name route's unpaged pass meanwhile",
        &passed(
            &handler,
            7,
            request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]),
        )
        .await,
    );
    out(
        bound,
        "4 bob's page 1 of 2",
        &passed(&handler, 9, page(&longer, json!([parts[2]]), "hers", 1, 2)).await,
    );
    let four = request(vec![
        ck("m1", 1, "a"),
        ck("m2", 2, "b"),
        ck("m3", 3, "c"),
        ck("m4", 4, "d"),
    ]);
    let fours = four["messages"].as_array().unwrap().clone();
    let hers = |index: usize| {
        let messages = if index == 0 {
            json!([fours[0], fours[1], fours[2]])
        } else {
            json!([fours[3]])
        };
        page(&four, messages, "hers-2", index, 2)
    };
    let other = || page(&four, json!([fours[0], fours[1]]), "theirs-2", 0, 2);
    out(
        bound,
        "5 bob's page 0 of 2, a second series",
        &passed(&handler, 9, hers(0)).await,
    );
    out(
        bound,
        "6 the no-name route's page 0 of 2 meanwhile",
        &passed(&handler, 7, other()).await,
    );
    out(
        bound,
        "7 bob's page 1 of 2",
        &passed(&handler, 9, hers(1)).await,
    );
    out(
        bound,
        "8 the no-name route's page 0 of 2, sent again",
        &passed(&handler, 7, other()).await,
    );
    let logs = handler.transform_page_discard_logs.lock().unwrap().clone();
    println!("BOUND\t{bound}\t9 the daemon's lines of ended series\t{logs:?}");
}

/// Held by the default branch and by the prototype's last form, and not by its first clause alone (`039e72244e`): two
/// routes that the daemon both serves the session, under two readers, meet as the wire document says of two routes of
/// a session ("A live collection from another route is left intact"). A series of the named route holds the other
/// route's unpaged pass back and is then applied.
#[tokio::test(flavor = "current_thread")]
async fn a_series_of_a_served_route_of_another_reader_is_left_intact() {
    let (handler, _store, _dir, _roots) = page_site(None).await;
    let served = passed(
        &handler,
        9,
        request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]),
    )
    .await;
    assert!(served.contains("\"committed\":true"), "{served}");
    let longer = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b"), ck("m3", 3, "c")]);
    let parts = longer["messages"].as_array().unwrap().clone();
    let first = passed(
        &handler,
        9,
        page(&longer, json!([parts[0], parts[1]]), "hers", 0, 2),
    )
    .await;
    assert!(first.contains("\"staged\":true"), "{first}");
    let held_back = passed(
        &handler,
        7,
        request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]),
    )
    .await;
    assert_eq!(
        held_back,
        "authority_transform_page_in_progress: transform is blocked until all transform pages arrive"
    );
    let last = passed(&handler, 9, page(&longer, json!([parts[2]]), "hers", 1, 2)).await;
    assert!(last.contains("\"committed\":true"), "{last}");
}

/// The daemon behind a restart: a handler with no memory of its own over the site's store, with route 7 at the first
/// root under no name, route 8 at the second root and route 9 at the first root as `bob`, all under the session's id.
/// This process then holds the session proven for no route until a pass of it is accepted.
fn behind_a_restart(store: &Arc<MemoryStore>, roots: &[PathBuf; 3]) -> Handler {
    let handler = Handler::with_producer_factory_config_resolver(
        Arc::new(TestProducerFactory {
            state: Arc::new(ProducerState::default()),
        }),
        default_test_config(),
        Arc::new(MissingSessionResolver),
    );
    handler.install_store_for_test(Arc::clone(store));
    handler.kernel.set_expected(false);
    bind_under(&handler, 7, &roots[0], "ses", None);
    bind_under(&handler, 8, &roots[1], "ses", None);
    bind_under(&handler, 9, &roots[0], "ses", Some("bob"));
    handler
}

/// What the prototype leaves behind a restart of the daemon, and what it still holds there.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_behind_a_restart_of_the_daemon() {
    let bound = "page-collector/behind a restart";
    let (first, store, _dir, roots) = page_site(None).await;
    drop(first);
    let theirs = pass_of("ses", "x1", 1, "another conversation");
    let parked = || page(&theirs, theirs["messages"].clone(), "theirs", 0, 3);
    let longer = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b"), ck("m3", 3, "c")]);
    let parts = longer["messages"].as_array().unwrap().clone();
    let own_first = |id: &str| page(&longer, json!([parts[0], parts[1]]), id, 0, 2);
    let own_last = |id: &str| page(&longer, json!([parts[2]]), id, 1, 2);

    let handler = behind_a_restart(&store, &roots);
    out(
        bound,
        "a1 the second root's page 0 of 3",
        &passed(&handler, 8, parked()).await,
    );
    out(
        bound,
        "a2 the owner's first pass behind the restart, unpaged",
        &passed(
            &handler,
            7,
            request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]),
        )
        .await,
    );
    out(
        bound,
        "a3 the second root's page 0 of 3, sent again",
        &passed(&handler, 8, parked()).await,
    );
    out(
        bound,
        "a4 the owner's page 0 of 2",
        &passed(&handler, 7, own_first("own-a")).await,
    );
    out(
        bound,
        "a5 the owner's page 1 of 2",
        &passed(&handler, 7, own_last("own-a")).await,
    );

    let handler = behind_a_restart(&store, &roots);
    out(
        bound,
        "b1 the second root's page 0 of 3",
        &passed(&handler, 8, parked()).await,
    );
    out(
        bound,
        "b2 the owner's first pass behind the restart, paged: page 0 of 2",
        &passed(&handler, 7, own_first("own-b")).await,
    );
    out(
        bound,
        "b3 the owner's page 0 of 2, sent again",
        &passed(&handler, 7, own_first("own-b")).await,
    );
    out(
        bound,
        "b4 the owner's page 1 of 2",
        &passed(&handler, 7, own_last("own-b")).await,
    );

    let handler = behind_a_restart(&store, &roots);
    let hers = request(vec![
        ck("m1", 1, "a"),
        ck("m2", 2, "b"),
        ck("m3", 3, "c"),
        ck("m4", 4, "d"),
    ]);
    let fours = hers["messages"].as_array().unwrap().clone();
    out(
        bound,
        "c1 bob's first pass behind the restart, paged: page 0 of 2",
        &passed(
            &handler,
            9,
            page(&hers, json!([fours[0], fours[1], fours[2]]), "hers", 0, 2),
        )
        .await,
    );
    out(
        bound,
        "c2 the no-name route's unpaged pass meanwhile",
        &passed(&handler, 7, longer.clone()).await,
    );
    out(
        bound,
        "c3 bob's page 1 of 2",
        &passed(&handler, 9, page(&hers, json!([fours[3]]), "hers", 1, 2)).await,
    );
    let logs = handler.transform_page_discard_logs.lock().unwrap().clone();
    println!("BOUND\t{bound}\tc4 the daemon's lines of ended series\t{logs:?}");
}
