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

/// A first page of a foreign route ends the series that the owner has under way, and the owner's next page is refused.
#[tokio::test(flavor = "current_thread")]
async fn bounds_census_a_foreign_first_page_ends_the_owners_series() {
    let bound = "page-collector/owner's series";
    let (handler, _store, _dir, _roots) = page_site(None).await;
    let own = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]);
    let halves = own["messages"].as_array().unwrap().clone();
    let first = page(&own, json!([halves[0]]), "own", 0, 2);
    let last = page(&own, json!([halves[1]]), "own", 1, 2);
    out(
        bound,
        "1 the owner's page 0 of 2",
        &passed(&handler, 7, first.clone()).await,
    );
    let theirs = pass_of("ses", "x1", 1, "another conversation");
    let foreign = page(&theirs, theirs["messages"].clone(), "theirs", 0, 2);
    out(
        bound,
        "2 the second root's page 0 of 2",
        &passed(&handler, 8, foreign.clone()).await,
    );
    out(
        bound,
        "3 the owner's page 1 of 2",
        &passed(&handler, 7, last.clone()).await,
    );
    out(
        bound,
        "4 the owner's page 0 of 2, sent again",
        &passed(&handler, 7, first.clone()).await,
    );
    out(
        bound,
        "5 the second root's page 0 of 2, sent again",
        &passed(&handler, 8, foreign).await,
    );
    out(
        bound,
        "6 the owner's page 1 of 2",
        &passed(&handler, 7, last.clone()).await,
    );
    out(
        bound,
        "7 the owner's page 0 of 2, a third time",
        &passed(&handler, 7, first).await,
    );
    out(
        bound,
        "8 the owner's page 1 of 2",
        &passed(&handler, 7, last).await,
    );
}
