//! A statement the user typed and the user's later correction of it, extracted in the other order.
//!
//! The harness runs the extraction model and tells the daemon how each call ended (`memory.capture.submit`), so a
//! statement whose call reached no provider waits for its retry while a message typed behind it is extracted, and a
//! statement typed in one harness waits for that harness while another extracts its own queue. These tests stand in
//! the harness's place and write the answer a model gives.
//!
//! Each test starts the daemon in a child process of its own, because the summarizer chain that reads captured text
//! is set in the user's tier alone, and because the tests step the wall clock past the dispatch backoff.
//! The two tests of the outside seat `outside-attack-faults` (h96) of the portable memory interface campaign stand
//! first.

#![cfg(unix)]

mod support;

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};

const CHILD: &str = "EIDNARA_TEST_CAPTURE_LATE_EXTRACTION_CHILD";
const MODEL: &str = "test/model";
/// Longer than the longest dispatch backoff, 128 s.
const PAST_THE_BACKOFF_MS: i64 = 129_000;
const HOUR_MS: i64 = 60 * 60 * 1000;
const FIRST: &str = "Use port 4321 for the staging server.";
const CORRECTION: &str = "Use port 5000 for the staging server, not 4321.";
/// A statement that shares no content word with the two.
const OTHER: &str = "Always run the linter before a commit.";
/// The route [`start`] binds, a Pi session's.
const PI: RouteHandle = RouteHandle {
    channel: 7,
    epoch: 1,
};
const PI_SESSION: (RouteHandle, &str) = (PI, SESSION);
/// A second session of the project, in OpenCode.
const SECOND: &str = "second-session";

/// Whether this process is the parent of the test `name`: it then runs the test in a child whose user tier names
/// the summarizer chain, and fails with the child's output where the child fails.
fn ran_in_a_child(name: &str) -> bool {
    ran_in_a_child_under(name, json!({"history_summarizer": {"model": MODEL}}))
}

/// [`ran_in_a_child`] for a child whose user tier holds `settings`.
fn ran_in_a_child_under(name: &str, settings: Value) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let config_home = tempfile::tempdir().unwrap();
    let config_dir = config_home.path().join("eidnara");
    std::fs::create_dir(&config_dir).unwrap();
    std::fs::write(config_dir.join("eidnara.jsonc"), settings.to_string()).unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("XDG_CONFIG_HOME", config_home.path())
        .env(CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{stderr}"
    );
    true
}

async fn start() -> KernelDaemon {
    KernelDaemon::start_with(StartOptions {
        user_tier: true,
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await
}

/// Binds the OpenCode session [`SECOND`] of the daemon's project.
async fn bind_opencode(daemon: &KernelDaemon) -> RouteHandle {
    let route = RouteHandle {
        channel: 9,
        epoch: 1,
    };
    let identity = route_identity(daemon.project(), "opencode", SECOND);
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    route
}

async fn next(daemon: &KernelDaemon) -> Value {
    daemon
        .call(json!({"method": "memory.capture.next", "session_id": SESSION, "model": MODEL}))
        .await
}

/// Takes the next extraction work and reports that its call reached no provider, so its message waits for a retry.
async fn fail_the_next_call(daemon: &KernelDaemon) {
    let work = next(daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "error": "provider_unavailable"}),
        )
        .await;
    assert_eq!(settled["state"], "pending", "{settled}");
}

/// The stored rows of the domain `memory` whose text holds `statement`. The statement's record of the domain
/// `user-statements`, which a capture writes beside its memory, is not counted.
async fn stored_of(daemon: &KernelDaemon, statement: &str) -> usize {
    rows_of(daemon, "explicit_search", statement).await
}

/// The rows [`stored_of`] counts that the next session is given unasked.
async fn delivered_of(daemon: &KernelDaemon, statement: &str) -> usize {
    rows_of(daemon, "auto_inject", statement).await
}

async fn rows_of(daemon: &KernelDaemon, surface: &str, statement: &str) -> usize {
    let read = daemon.read(surface, None, None).await;
    read["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("the read answers rows: {read}"))
        .iter()
        .filter(|row| row["object"]["domain_id"] == "memory" && row.to_string().contains(statement))
        .count()
}

/// A whole answer for every message of `work`'s prompt, each memory quoting its own message.
fn whole_answer(work: &Value) -> Value {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            json!({"message_id": message["id"], "memories": [{
                "category": "PROJECT_RULES",
                "content": message["text"],
                "quote": message["text"],
                "speaker": "user",
            }]})
        })
        .collect();
    json!(json!({"version": 1, "decisions": decisions}).to_string())
}

/// Queues one message.
async fn offer_on(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    (id, role, text): (&str, &str, &str),
) {
    let offered = daemon
        .call_on(
            route,
            json!({"method": "memory.capture", "session_id": session, "messages": [
                {"id": id, "role": role, "text": text},
            ]}),
        )
        .await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
}

/// Takes the next extraction work and submits the answer that quotes each message of its prompt whole, with the
/// members `links` gives for the id of the first offered memory. Returns the prompt.
async fn extract_on(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    links: impl Fn(&Value) -> Value,
) -> Value {
    let work = daemon
        .call_on(
            route,
            json!({"method": "memory.capture.next", "session_id": session, "model": MODEL}),
        )
        .await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let mut answer: Value = serde_json::from_str(whole_answer(&work).as_str().unwrap()).unwrap();
    for decision in answer["decisions"].as_array_mut().unwrap() {
        let memory = &mut decision["memories"][0];
        let links = links(&prompt["existing_memories"][0]["id"]);
        for (name, value) in links.as_object().unwrap() {
            memory[name] = value.clone();
        }
    }
    let settled = daemon
        .call_on(
            route,
            json!({"method": "memory.capture.submit", "session_id": session, "lease": work["lease"],
                "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    prompt
}

/// The call for the first statement reaches no provider, and while that statement waits for its backoff the user
/// types a correction of it, which is extracted and stored first. The answer for the first statement then names the
/// correction as the statement it replaces, as a model names one for a message that contradicts a stored statement.
#[tokio::test]
async fn a_correction_outlives_the_late_extraction_of_the_statement_it_corrects() {
    if ran_in_a_child("a_correction_outlives_the_late_extraction_of_the_statement_it_corrects") {
        return;
    }
    let offer = |id: &str, text: &str| {
        json!({"method": "memory.capture", "session_id": SESSION, "messages": [
            {"id": id, "role": "user", "text": text},
        ]})
    };
    let daemon = start().await;
    daemon.call(offer("typed-1", FIRST)).await;
    fail_the_next_call(&daemon).await;

    // The queue holds one ripe source, the correction. The clock set back behind it keeps the first statement in
    // its backoff of one second however slow the host is.
    daemon.call(offer("typed-2", CORRECTION)).await;
    kernel::test_clock::step(-HOUR_MS);
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt = work["prompt"].as_str().unwrap();
    assert!(
        prompt.contains(CORRECTION) && !prompt.contains(FIRST),
        "{prompt}"
    );
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, CORRECTION).await, 1);

    kernel::test_clock::step(HOUR_MS + PAST_THE_BACKOFF_MS);
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    let offered = &prompt["existing_memories"][0];
    assert!(
        offered["content"].as_str().unwrap().contains(CORRECTION),
        "{prompt}"
    );
    let answer = json!({"version": 1, "decisions": [{"message_id": prompt["messages"][0]["id"], "memories": [{
        "category": "PROJECT_RULES",
        "content": FIRST,
        "quote": FIRST,
        "speaker": "user",
        "replaces": offered["id"],
    }]}]});
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let (first, correction) = (
        stored_of(&daemon, FIRST).await,
        stored_of(&daemon, CORRECTION).await,
    );
    daemon.shutdown().await;
    assert_eq!(
        correction, 1,
        "the correction is served behind the late extraction of the statement it corrects; the first statement \
         is served {first} times, and the correction was offered to its extraction as {offered}"
    );
}

/// The same replacement with no failed call, where a project is worked from two harnesses. The first statement is
/// typed in Pi and waits there, since Pi alone drains the sources typed in Pi. The correction is typed in an
/// OpenCode session of the project and extracted there. Pi's drain follows.
#[tokio::test]
async fn a_correction_typed_in_another_harness_outlives_the_late_extraction_of_the_statement_it_corrects()
 {
    if ran_in_a_child(
        "a_correction_typed_in_another_harness_outlives_the_late_extraction_of_the_statement_it_corrects",
    ) {
        return;
    }
    let daemon = start().await;
    daemon
        .call(
            json!({"method": "memory.capture", "session_id": SESSION, "messages": [
                {"id": "typed-1", "role": "user", "text": FIRST},
            ]}),
        )
        .await;

    let opencode = bind_opencode(&daemon).await;
    daemon
        .call_on(
            opencode,
            json!({"method": "memory.capture", "session_id": SECOND, "messages": [
                {"id": "typed-2", "role": "user", "text": CORRECTION},
            ]}),
        )
        .await;
    let work = daemon
        .call_on(
            opencode,
            json!({"method": "memory.capture.next", "session_id": SECOND, "model": MODEL}),
        )
        .await;
    assert_eq!(work["state"], "work", "{work}");
    let settled = daemon
        .call_on(
            opencode,
            json!({"method": "memory.capture.submit", "session_id": SECOND,
                "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, CORRECTION).await, 1);

    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    let offered = &prompt["existing_memories"][0];
    let answer = json!({"version": 1, "decisions": [{"message_id": prompt["messages"][0]["id"], "memories": [{
        "category": "PROJECT_RULES",
        "content": FIRST,
        "quote": FIRST,
        "speaker": "user",
        "replaces": offered["id"],
    }]}]});
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let (first, correction) = (
        stored_of(&daemon, FIRST).await,
        stored_of(&daemon, CORRECTION).await,
    );
    daemon.shutdown().await;
    assert_eq!(
        correction, 1,
        "the correction is served behind the late extraction of the statement it corrects; the first statement \
         is served {first} times, and the correction was offered to its extraction as {offered}"
    );
}

/// Types the first statement, whose call reaches no provider, and sets the clock back an hour. Then types `second`
/// as `role`, which is extracted and stored, and leaves the first statement ripe for its retry. The hour keeps the
/// first statement in its backoff however slow the host is.
async fn store_the_second_first(daemon: &KernelDaemon, (role, second): (&str, &str)) {
    offer_on(daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    fail_the_next_call(daemon).await;
    kernel::test_clock::step(-HOUR_MS);
    offer_on(daemon, PI_SESSION, ("typed-2", role, second)).await;
    extract_on(daemon, PI_SESSION, no_links).await;
    assert_eq!(
        (
            stored_of(daemon, FIRST).await,
            stored_of(daemon, second).await
        ),
        (0, 1),
        "the second message is stored and the first waits"
    );
    kernel::test_clock::step(HOUR_MS + PAST_THE_BACKOFF_MS);
}

/// Checks that the Pi queue is drained, with `completed` sources settled in the project and none failed.
async fn assert_drained(daemon: &KernelDaemon, completed: i64) {
    let ended = next(daemon).await;
    assert_eq!(
        (&ended["state"], &ended["completed"], &ended["failed"]),
        (&json!("ready"), &json!(completed), &json!(0)),
        "every source is settled: {ended}"
    );
}

fn no_links(_: &Value) -> Value {
    json!({})
}

fn replaces(stored: &Value) -> Value {
    json!({"replaces": stored})
}

/// The clock is set back an hour between the two messages, so the correction carries the earlier stamp. A rule that
/// orders the two by a stamp takes the replacement.
#[tokio::test]
async fn a_correction_outlives_the_late_extraction_behind_a_clock_set_back() {
    if ran_in_a_child("a_correction_outlives_the_late_extraction_behind_a_clock_set_back") {
        return;
    }
    let daemon = start().await;
    store_the_second_first(&daemon, ("user", CORRECTION)).await;
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    assert_eq!(
        prompt["existing_memories"][0]["can_replace"], false,
        "{prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (0, 1),
        "the correction alone is served"
    );
    assert_eq!(delivered_of(&daemon, CORRECTION).await, 1);
    assert_drained(&daemon, 2).await;
    daemon.shutdown().await;
}

/// The correction is stored under the user's label for explicit search alone, as a request of its own turn. A rule
/// over the statements that are delivered unasked takes the replacement.
#[tokio::test]
async fn a_correction_kept_for_search_alone_is_a_later_statement() {
    if ran_in_a_child("a_correction_kept_for_search_alone_is_a_later_statement") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, |_| json!({"lifetime": "request"})).await;
    assert_eq!(
        (
            stored_of(&daemon, CORRECTION).await,
            delivered_of(&daemon, CORRECTION).await
        ),
        (1, 0),
        "the correction is stored for search alone"
    );
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(
        prompt["existing_memories"][0]["can_replace"], false,
        "{prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (0, 1)
    );
    daemon.shutdown().await;
}

/// Three messages in the order they are typed: the first in Pi, the second in OpenCode, the third in Pi. The second
/// is stored first, and one batch then holds the first and the third, each naming it. The third typed replaces it
/// and the first does not. A rule that compares the batch's earliest source for both refuses the third.
///
/// A batch lists its messages by their stamps. With the clock set back ahead of the third message, the batch opens
/// with the third, and a rule that reads the queue behind the batch's first message misses the second.
#[tokio::test]
async fn a_third_statement_replaces_the_correction_that_the_first_leaves_in_place() {
    if ran_in_a_child("a_third_statement_replaces_the_correction_that_the_first_leaves_in_place") {
        return;
    }
    const THIRD: &str = "Use port 6000 for the staging server, not 5000.";
    for (step_ms, batch) in [(0, [FIRST, THIRD]), (-HOUR_MS, [THIRD, FIRST])] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        assert_eq!(stored_of(&daemon, CORRECTION).await, 1);
        kernel::test_clock::step(step_ms);
        offer_on(&daemon, PI_SESSION, ("typed-3", "user", THIRD)).await;
        kernel::test_clock::step(-step_ms);

        let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
        assert_eq!(
            [
                &prompt["messages"][0]["text"],
                &prompt["messages"][1]["text"]
            ],
            batch,
            "one batch holds the two: {prompt}"
        );
        assert_eq!(
            prompt["existing_memories"][0]["can_replace"], true,
            "the third statement may replace it: {prompt}"
        );
        assert_eq!(
            (
                stored_of(&daemon, FIRST).await,
                stored_of(&daemon, CORRECTION).await,
                stored_of(&daemon, THIRD).await
            ),
            (0, 0, 1),
            "the third statement alone is served"
        );
        assert_drained(&daemon, 3).await;
        daemon.shutdown().await;
    }
}

/// A message queued again under its id with other words holds two places in the queue, one on each side of the
/// first statement. Its last place counts. A rule that reads the first one takes the replacement.
#[tokio::test]
async fn a_message_queued_twice_counts_at_its_last_place() {
    if ran_in_a_child("a_message_queued_twice_counts_at_its_last_place") {
        return;
    }
    const BEFORE_THE_EDIT: &str = "Name each branch after its ticket.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", OTHER)).await;
    offer_on(&daemon, opencode, ("edited", "user", BEFORE_THE_EDIT)).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("edited", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    let offered = &prompt["existing_memories"][0];
    assert!(
        offered["content"].as_str().unwrap().contains(CORRECTION),
        "{prompt}"
    );
    assert_eq!(
        (
            prompt["messages"].as_array().map(Vec::len),
            &offered["can_replace"]
        ),
        (Some(2), &json!(false)),
        "both messages of the batch arrived ahead of it: {prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, OTHER).await,
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (1, 0, 1)
    );
    daemon.shutdown().await;
}

/// The statement stored from a message's first words is replaced by its edited words, which hold the message's last
/// place in the queue. The batch opens with an earlier message, so the queue is read from ahead of that place. A rule
/// that counts a message as typed behind itself keeps the first words.
#[tokio::test]
async fn an_edited_message_replaces_the_statement_of_its_first_words() {
    if ran_in_a_child("an_edited_message_replaces_the_statement_of_its_first_words") {
        return;
    }
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("edited", "user", FIRST)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("edited", "user", CORRECTION)).await;
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(
        (
            prompt["messages"].as_array().map(Vec::len),
            &prompt["existing_memories"][0]["can_replace"]
        ),
        (Some(2), &json!(true)),
        "{prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, OTHER).await,
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (1, 0, 1)
    );
    daemon.shutdown().await;
}

/// A user's statement replaces an assistant's report of a later message. A rule over every memory capture wrote
/// protects the report.
#[tokio::test]
async fn a_statement_replaces_a_later_assistants_report() {
    if ran_in_a_child("a_statement_replaces_a_later_assistants_report") {
        return;
    }
    const REPORT: &str = "The staging server listens on port 5000.";
    let daemon = start().await;
    store_the_second_first(&daemon, ("assistant", REPORT)).await;
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(
        prompt["existing_memories"][0]["can_replace"], true,
        "{prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, REPORT).await
        ),
        (1, 0),
        "the user's statement replaced the report"
    );
    daemon.shutdown().await;
}

/// The links of the earlier statement that are released with its fact stored: a contest the model names itself, and
/// a replacement of another category, which contests an approved target elsewhere. Neither leaves a contest on the
/// later statement. The same contest named in typed order is the control: it is recorded.
#[tokio::test]
async fn a_later_statement_takes_no_contest_from_an_earlier_message() {
    if ran_in_a_child("a_later_statement_takes_no_contest_from_an_earlier_message") {
        return;
    }
    let contests = |stored: &Value| json!({"contests": [stored]});
    for (links, named) in [
        (
            &contests as &dyn Fn(&Value) -> Value,
            "a contest of its own",
        ),
        (
            &|stored| json!({"category": "CONFIG_VALUES", "replaces": stored}),
            "a replacement of another category",
        ),
    ] {
        let daemon = start().await;
        store_the_second_first(&daemon, ("user", CORRECTION)).await;
        let prompt = extract_on(&daemon, PI_SESSION, links).await;
        assert_eq!(
            prompt["existing_memories"][0]["can_replace"], false,
            "{prompt}"
        );
        assert_eq!(
            (
                stored_of(&daemon, FIRST).await,
                stored_of(&daemon, CORRECTION).await,
                stored_of(&daemon, "contested_by").await
            ),
            (1, 1, 0),
            "{named}: both are stored and neither is contested"
        );
        daemon.shutdown().await;
    }

    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, PI_SESSION, contests).await;
    assert_eq!(stored_of(&daemon, "contested_by").await, 1);
    daemon.shutdown().await;
}

/// The control: a statement and then its correction, extracted in the order they are typed. The correction
/// replaces the statement. Two messages stand behind the correction, one under the statement's message id in another
/// session and one in the statement's session under another id. A rule that finds a statement's place by one of the
/// two alone refuses the replacement.
#[tokio::test]
async fn a_correction_extracted_in_typed_order_replaces_its_statement() {
    if ran_in_a_child("a_correction_extracted_in_typed_order_replaces_its_statement") {
        return;
    }
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", CORRECTION)).await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, opencode, ("typed-1", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", OTHER)).await;
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(
        prompt["existing_memories"][0]["can_replace"], true,
        "{prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (0, 1),
        "the correction replaced its statement"
    );
    daemon.shutdown().await;
}

/// The correction's session is deleted, and its row leaves the queue. No order is left to compare, so the earlier
/// statement replaces the correction, as it did ahead of the rule.
#[tokio::test]
async fn a_statement_whose_queue_row_is_gone_stays_replaceable() {
    if ran_in_a_child("a_statement_whose_queue_row_is_gone_stays_replaceable") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let deleted = daemon
        .call_on(
            opencode.0,
            json!({"method": "session.delete", "session_id": SECOND}),
        )
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(stored_of(&daemon, CORRECTION).await, 1);
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(
        prompt["existing_memories"][0]["can_replace"], true,
        "{prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (1, 0)
    );
    daemon.shutdown().await;
}

/// Extracts and stores the correction `later` while the message `first` waits behind a failed call, then answers
/// for `first` with the memories that `memories` gives for the id under which the correction is offered.
async fn answer_behind_the_correction(
    first: &str,
    later: &str,
    memories: impl Fn(&Value) -> Value,
) -> KernelDaemon {
    let offer = |id: &str, text: &str| {
        json!({"method": "memory.capture", "session_id": SESSION, "messages": [
            {"id": id, "role": "user", "text": text},
        ]})
    };
    let submit = |work: &Value, output: String| {
        json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": output})
    };
    let daemon = start().await;
    daemon.call(offer("typed-1", first)).await;
    fail_the_next_call(&daemon).await;
    daemon.call(offer("typed-2", later)).await;
    kernel::test_clock::step(-HOUR_MS);
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let output = whole_answer(&work).as_str().unwrap().to_owned();
    let settled = daemon.call(submit(&work, output)).await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(stored_of(&daemon, later).await, 1);

    kernel::test_clock::step(HOUR_MS + PAST_THE_BACKOFF_MS);
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let offered = &prompt["existing_memories"][0];
    assert!(
        offered["content"].as_str().unwrap().contains(later),
        "{prompt}"
    );
    let answer = json!({"version": 1, "decisions": [
        {"message_id": prompt["messages"][0]["id"], "memories": memories(&offered["id"])}]});
    let settled = daemon.call(submit(&work, answer.to_string())).await;
    assert_eq!(settled["state"], "processed", "{settled}");
    daemon
}

/// The late answer for the first message quotes the value alone and names the correction as the statement it
/// replaces. The value shares no word with the correction, so the link is released and the proposal stays. Its
/// sentence states the value that the correction corrected, so the proposal is stored by its own words: a build
/// that judges the link on the cut and then widens the cut stores that sentence as the user's statement.
#[tokio::test]
async fn a_cut_that_named_the_correction_is_not_stored_as_the_sentence_it_corrects() {
    if ran_in_a_child("a_cut_that_named_the_correction_is_not_stored_as_the_sentence_it_corrects") {
        return;
    }
    const STATED: &str = "The staging port is 4321.";
    const LATER: &str = "The staging port is 5000.";
    let first = format!("{STATED} Nginx restarts nightly.");
    let daemon = answer_behind_the_correction(&first, LATER, |later| {
        json!([{"category": "PROJECT_RULES", "content": "The staging port was 4321.",
            "quote": "4321", "speaker": "user", "replaces": later}])
    })
    .await;
    let (old, later) = (
        stored_of(&daemon, STATED).await,
        stored_of(&daemon, LATER).await,
    );
    daemon.shutdown().await;
    assert_eq!(
        (old, later),
        (0, 1),
        "the sentence of the corrected value is stored {old} times beside the correction"
    );
}

/// The late answer quotes the value that a failure line holds and names the correction as the statement it
/// replaces, and quotes the line's first word beside it. The proposal of the value is dropped, and the line it
/// stands in joins no memory: a build that places failure lines by the kept quotations alone stores the line,
/// and the corrected value in it, beside its first word.
#[tokio::test]
async fn a_failure_line_of_a_dropped_value_joins_no_memory() {
    if ran_in_a_child("a_failure_line_of_a_dropped_value_joins_no_memory") {
        return;
    }
    const VALUE: &str = "the staging port is 4321";
    const LATER: &str = "The staging port is 5000.";
    let first = format!("error: {VALUE}\nNginx restarts nightly.");
    let daemon = answer_behind_the_correction(&first, LATER, |later| {
        json!([
            {"category": "PROJECT_RULES", "content": "The staging port was 4321.",
                "quote": VALUE, "speaker": "user", "replaces": later},
            {"category": "PROJECT_RULES", "content": "The deploy reported an error.",
                "quote": "error", "speaker": "user"},
        ])
    })
    .await;
    let (old, word, later) = (
        stored_of(&daemon, VALUE).await,
        stored_of(&daemon, "error").await,
        stored_of(&daemon, LATER).await,
    );
    daemon.shutdown().await;
    assert_eq!(
        (old, word, later),
        (0, 1, 1),
        "the corrected value is stored {old} times beside the correction"
    );
}

/// Takes the work of `session` until its queue is drained. A reading of one message, of its statements or of its
/// changes, is answered with what `read` gives for its prompt, and an extraction with the memories that `extract`
/// gives for a message's text and the id of the first offered memory.
async fn drain_on(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    read: impl Fn(&Value) -> Value,
    extract: impl Fn(&str, &Value) -> Value,
) {
    for _ in 0..8 {
        let call = json!({"method": "memory.capture.next", "session_id": session, "model": MODEL});
        let work = daemon.call_on(route, call).await;
        if work["state"] != "work" {
            return;
        }
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let output = if prompt.get("message").is_some() {
            read(&prompt)
        } else {
            {
                let offered = &prompt["existing_memories"][0]["id"];
                let decisions: Vec<Value> = (prompt["messages"].as_array().unwrap().iter())
                    .map(|message| {
                        let memories = extract(message["text"].as_str().unwrap(), offered);
                        json!({"message_id": message["id"], "memories": memories})
                    })
                    .collect();
                json!({"version": 1, "decisions": decisions})
            }
        };
        let settled = daemon
            .call_on(
                route,
                json!({"method": "memory.capture.submit", "session_id": session, "lease": work["lease"],
                    "model": work["model"], "output": output.to_string()}),
            )
            .await;
        assert_eq!(settled["state"], "processed", "{settled}");
    }
    panic!("the queue of {session} did not drain");
}

/// The first message waits in Pi while its correction is typed and extracted in OpenCode. The late answer for the
/// first message names the correction as the statement that its first sentence replaces, and a statement reading
/// names that sentence as the lead of the second. The proposal is dropped, and the lead with it: a build that
/// keeps a lead ahead of the drop delivers the corrected value in front of the second sentence.
#[tokio::test]
async fn a_lead_of_a_dropped_value_is_not_kept() {
    let settings = json!({
        "history_summarizer": {"model": MODEL},
        "memory": {"statement_reading": {"enabled": true}},
    });
    if ran_in_a_child_under("a_lead_of_a_dropped_value_is_not_kept", settings) {
        return;
    }
    const STATED: &str = "The staging port is 4321.";
    const BESIDE: &str = "Nginx restarts nightly.";
    const LATER: &str = "The staging port is 5000.";
    let whole = |text: &str| json!({"category": "PROJECT_RULES", "content": text, "quote": text, "speaker": "user"});
    let daemon = start().await;
    let first = format!("{STATED} {BESIDE}");
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", &first)).await;
    let opencode = bind_opencode(&daemon).await;
    offer_on(&daemon, (opencode, SECOND), ("typed-2", "user", LATER)).await;
    drain_on(
        &daemon,
        (opencode, SECOND),
        |_| json!({"statements": []}),
        |text, _| json!([whole(text)]),
    )
    .await;
    assert_eq!(stored_of(&daemon, LATER).await, 1);

    drain_on(
        &daemon,
        PI_SESSION,
        |_| {
            json!({"statements": [{"quote": BESIDE, "lead": STATED, "holds": "lasting",
                "speaker": "user", "category": "PROJECT_RULES"}]})
        },
        |_, later| {
            let mut stated = whole(STATED);
            stated["replaces"] = later.clone();
            json!([stated])
        },
    )
    .await;
    let (old, beside, later) = (
        stored_of(&daemon, STATED).await,
        stored_of(&daemon, BESIDE).await,
        stored_of(&daemon, LATER).await,
    );
    daemon.shutdown().await;
    assert_eq!(
        (old, beside, later),
        (0, 1, 1),
        "the corrected value is stored {old} times beside the correction"
    );
}

/// The user states a value in Pi and states it again in OpenCode, where the second statement is extracted and an
/// assistant's observation then contests it. The late answer for the first message names the contested statement
/// as the memory that already holds its words. The contest stays: a build that keeps the copy lets words typed
/// ahead of the observation settle it. In typed order, with the repeat typed behind the observation, the same
/// answer settles the contest.
#[tokio::test]
async fn a_repeat_typed_ahead_of_a_contested_statement_settles_no_contest() {
    if ran_in_a_child("a_repeat_typed_ahead_of_a_contested_statement_settles_no_contest") {
        return;
    }
    const STATED: &str = "The staging port is 5000.";
    const OBSERVED: &str = "The config file sets the staging port to 6000.";
    let whole = |text: &str| json!({"category": "PROJECT_RULES", "content": text, "quote": text, "speaker": "user"});
    let nothing = |_: &Value| json!({"statements": []});
    for (late, contests) in [(true, 1), (false, 0)] {
        let daemon = start().await;
        let first = format!("{STATED} Nginx restarts nightly.");
        let opencode = bind_opencode(&daemon).await;
        if late {
            offer_on(&daemon, PI_SESSION, ("typed-1", "user", &first)).await;
        }
        offer_on(&daemon, (opencode, SECOND), ("typed-2", "user", STATED)).await;
        drain_on(&daemon, (opencode, SECOND), nothing, |text, _| {
            json!([whole(text)])
        })
        .await;
        offer_on(
            &daemon,
            (opencode, SECOND),
            ("typed-3", "assistant", OBSERVED),
        )
        .await;
        drain_on(&daemon, (opencode, SECOND), nothing, |text, statement| {
            json!([{"category": "PROJECT_RULES", "content": text, "quote": text, "contests": [statement]}])
        })
        .await;
        assert_eq!(stored_of(&daemon, "contested_by").await, 1);
        if !late {
            offer_on(&daemon, PI_SESSION, ("typed-1", "user", &first)).await;
        }
        let work = next(&daemon).await;
        assert_eq!(work["state"], "work", "{work}");
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let rows = prompt["existing_memories"].as_array().unwrap();
        let statement = (rows.iter())
            .find(|row| {
                row["content"]
                    .as_str()
                    .is_some_and(|content| content.contains(STATED))
            })
            .unwrap_or_else(|| panic!("the statement is offered: {prompt}"));
        assert_eq!(statement["contested"], true, "{prompt}");
        let mut repeat = whole(STATED);
        repeat["duplicate_of"] = statement["id"].clone();
        let answer = json!({"version": 1, "decisions": [
            {"message_id": prompt["messages"][0]["id"], "memories": [repeat]}]});
        let settled = daemon
            .call(
                json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
                    "model": work["model"], "output": answer.to_string()}),
            )
            .await;
        assert_eq!(settled["state"], "processed", "{settled}");
        let kept = (
            stored_of(&daemon, STATED).await,
            stored_of(&daemon, "contested_by").await,
        );
        daemon.shutdown().await;
        assert_eq!(
            kept,
            (1, contests),
            "late {late}: the statement's rows and the contests on them"
        );
    }
}
