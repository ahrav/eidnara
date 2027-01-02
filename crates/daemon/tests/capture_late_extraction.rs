//! A statement the user typed and the user's later correction of it, extracted in the other order.
//!
//! The harness runs the extraction model and tells the daemon how each call ended (`memory.capture.submit`), so a
//! statement whose call reached no provider waits for its retry while a message typed behind it is extracted, and a
//! statement typed in one harness waits for that harness while another extracts its own queue. These tests stand in
//! the harness's place and write the answer a model gives. A statement read behind its correction replaces nothing: it
//! is kept for explicit search alone, and its record names the correction under `typed_before`.
//!
//! Each test starts the daemon in a child process of its own, because the summarizer chain that reads captured text
//! is set in the user's tier alone, and because the tests step the wall clock past the dispatch backoff.
//! The two tests of the outside seat `outside-attack-faults` (h96) of the portable memory interface campaign stand
//! first.

#![cfg(unix)]

mod support;
#[path = "capture_late_extraction/typed_time.rs"]
mod typed_time;

use daemon::kernel_route_fixtures::{
    intent, memory_decision_spec, route_identity, verify_decision,
};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use serde_json::{Value, json};
use support::applied::applied_messages;
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request, whole_answer};

const CHILD: &str = "EIDNARA_TEST_CAPTURE_LATE_EXTRACTION_CHILD";
const MODEL: &str = "test/model";
/// Longer than the longest dispatch backoff, 128 s.
const PAST_THE_BACKOFF_MS: i64 = 129_000;
const MINUTE_MS: i64 = 60 * 1000;
const FIRST: &str = "Use port 4321 for the staging server.";
const CORRECTION: &str = "Use port 5000 for the staging server, not 4321.";
/// A statement that shares no content word with the two.
const OTHER: &str = "Always run the linter before a commit.";
/// Words on the port that are stored under another label than the user's.
const REPORT: &str = "The staging server listens on port 5000.";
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
    ran_in_a_child_with(name, json!({}))
}

/// The same with `memory` as the tier's settings of memory.
fn ran_in_a_child_with(name: &str, memory: Value) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let config = json!({"history_summarizer": {"model": MODEL}, "memory": memory});
    support::user_tier_child::run_with_user_tier(name, CHILD, &config.to_string());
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
    memories_of(daemon, surface, statement).await.len()
}

async fn memories_of(daemon: &KernelDaemon, surface: &str, statement: &str) -> Vec<Value> {
    let read = daemon.read(surface, None, None).await;
    read["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("the read answers rows: {read}"))
        .iter()
        .filter(|row| row["object"]["domain_id"] == "memory" && row.to_string().contains(statement))
        .cloned()
        .collect()
}

/// The id and the record of the one stored memory of `statement`. A repeat that stands beside the memory's row is read
/// into the record under `stated_again`, as the row's next rewrite holds it.
async fn record_of(daemon: &KernelDaemon, statement: &str) -> (Value, Value) {
    let rows = memories_of(daemon, "explicit_search", statement).await;
    let [row] = rows.as_slice() else {
        panic!("one memory holds {statement}: {rows:?}");
    };
    let record = row["decision"]["payload"]["rationale"].as_str().unwrap();
    let mut record: Value = serde_json::from_str(record).unwrap();
    let id = row["object"]["object_id"].as_str().unwrap().to_owned();
    let repeats = daemon.store().newest_decision_events(
        std::slice::from_ref(&id),
        "stated_again",
        &kernel::applicability::EvalBudget::unbounded(),
    );
    if let Some(repeat) = repeats.unwrap().get(&id) {
        record["stated_again"] = serde_json::from_str(&repeat.summary).unwrap();
    }
    (json!(id), record)
}

/// The `<project-memory>` block that a new session of the project begins with, as the answer's JSON spells it: a line
/// break is a backslash and an `n`.
async fn next_block(daemon: &KernelDaemon) -> String {
    let route = RouteHandle {
        channel: 11,
        epoch: 1,
    };
    let identity = route_identity(daemon.project(), "pi", "next-session");
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    let request = json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "late-extraction",
        "serializer_profile": "owned-llmrunner", "session_id": "next-session", "render_config": "late-extraction",
        "messages": [{"mid": "m1", "ordinal": 1, "ck": {
            "role": "user",
            "content": [{"kind": {"type": "text", "text": "Which port?"}}],
            "meta": {"harness_id": "m1"},
        }}],
    });
    let served = daemon.call_on(route, request.clone()).await;
    let text = serde_json::to_string(&applied_messages(&request, &served)).unwrap();
    let start = text.find("<project-memory>").expect("the block");
    let end = text.find("</project-memory>").expect("the block's end");
    text[start..end].to_owned()
}

/// Checks that the correction stands alone: it is in the next session's block with no contest, and the first statement
/// is out of the block, found by a search, and recorded as typed before the correction.
async fn assert_the_correction_stands(daemon: &KernelDaemon) {
    let block = next_block(daemon).await;
    assert!(block.contains(CORRECTION), "{block}");
    assert!(!block.contains(FIRST), "{block}");
    let (_, record) = record_of(daemon, CORRECTION).await;
    assert_eq!(record.get("contested_by"), None, "{record}");
    assert_kept_for_search(daemon, FIRST, &["PROJECT_RULES"]).await;
}

/// Checks that the rows that hold `words` are one for each of `categories`, each stored under the user's label with
/// these words alone, for search, as typed before the stored correction.
async fn assert_kept_for_search(daemon: &KernelDaemon, words: &str, categories: &[&str]) {
    let (correction, _) = record_of(daemon, CORRECTION).await;
    let mut kept = Vec::new();
    for row in memories_of(daemon, "explicit_search", words).await {
        let decision = &row["decision"];
        let payload = &decision["payload"];
        let record: Value = serde_json::from_str(payload["rationale"].as_str().unwrap()).unwrap();
        assert_eq!(
            (
                &payload["summary"],
                &record["typed_before"],
                &record["lifetime"]
            ),
            (
                &json!(format!("User stated: {words}")),
                &correction,
                &json!("request")
            ),
            "{row}"
        );
        kept.push(decision["decision_kind"].as_str().unwrap().to_owned());
    }
    kept.sort();
    assert_eq!(kept, categories);
    assert_eq!(delivered_of(daemon, words).await, 0);
}

/// Queues one message.
async fn offer_on(daemon: &KernelDaemon, route: (RouteHandle, &str), message: (&str, &str, &str)) {
    offer_at(daemon, route, message, None).await;
}

/// [`offer_on`] with the time that the harness gives the message, where it gives one.
async fn offer_at(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    (id, role, text): (&str, &str, &str),
    typed_at_ms: Option<i64>,
) {
    let mut message = json!({"id": id, "role": role, "text": text});
    if let Some(typed_at_ms) = typed_at_ms {
        message["created_at_ms"] = json!(typed_at_ms);
    }
    let request = json!({"method": "memory.capture", "session_id": session, "messages": [message]});
    let offered = daemon.call_on(route, request).await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(1),
        "{offered}"
    );
}

/// Takes the next extraction work and submits the answer that quotes each message of its prompt whole, with the
/// members `links` gives for the offered memories. Where `links` gives a list, the answer holds one memory for each of
/// its entries. Returns the prompt.
async fn extract_on(
    daemon: &KernelDaemon,
    route: (RouteHandle, &str),
    links: impl Fn(&Value) -> Value,
) -> Value {
    answer_on(daemon, route, |work, prompt| {
        let mut answer: Value = serde_json::from_str(&whole_answer(work)).unwrap();
        for decision in answer["decisions"].as_array_mut().unwrap() {
            let whole = decision["memories"][0].take();
            let links = match links(&prompt["existing_memories"]) {
                Value::Array(each) => each,
                one => vec![one],
            };
            let linked = links.iter().map(|links| {
                let mut memory = whole.clone();
                for (name, value) in links.as_object().unwrap() {
                    memory[name] = value.clone();
                }
                memory
            });
            decision["memories"] = linked.collect();
        }
        answer
    })
    .await
}

/// Takes the next work and submits what `answer` gives for it and its prompt. Returns the prompt.
async fn answer_on(
    daemon: &KernelDaemon,
    (route, session): (RouteHandle, &str),
    answer: impl Fn(&Value, &Value) -> Value,
) -> Value {
    let work = daemon
        .call_on(
            route,
            json!({"method": "memory.capture.next", "session_id": session, "model": MODEL}),
        )
        .await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt = work["prompt"].as_str().unwrap();
    let prompt = serde_json::from_str(prompt).unwrap_or_else(|_| json!(prompt));
    let settled = daemon
        .call_on(
            route,
            json!({"method": "memory.capture.submit", "session_id": session, "lease": work["lease"],
                "model": work["model"], "output": answer(&work, &prompt).to_string()}),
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
    kernel::test_clock::step(-MINUTE_MS);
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

    kernel::test_clock::step(MINUTE_MS + PAST_THE_BACKOFF_MS);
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
    assert_eq!(
        correction, 1,
        "the correction is served behind the late extraction of the statement it corrects; the first statement \
         is served {first} times, and the correction was offered to its extraction as {offered}"
    );
    // The same message offered again is a replay of its settled source.
    daemon.call(offer("typed-1", FIRST)).await;
    assert_drained(&daemon, 2).await;
    assert_the_correction_stands(&daemon).await;
    daemon.shutdown().await;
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
    let asked = work["prompt"].as_str().unwrap();
    assert_eq!(
        asked,
        concat!(
            r#"{"existing_memories":[{"id":"m1","category":"PROJECT_RULES","#,
            r#""content":"User stated: Use port 5000 for the staging server, not 4321.","#,
            r#""can_replace":true,"user_statement":true}],"#,
            r#""messages":[{"id":"source_1","role":"user","text":"Use port 4321 for the staging server."}]}"#
        ),
        "the request offers the later rule as any other"
    );
    let prompt: Value = serde_json::from_str(asked).unwrap();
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
    assert_eq!(
        correction, 1,
        "the correction is served behind the late extraction of the statement it corrects; the first statement \
         is served {first} times, and the correction was offered to its extraction as {offered}"
    );
    assert_the_correction_stands(&daemon).await;
    daemon.shutdown().await;
}

/// Types the first statement, whose call reaches no provider, and sets the clock back a minute. Then types `second`
/// as `role`, which is extracted with the members `links` gives and stored, and leaves the first statement ripe for
/// its retry. The minute keeps the first statement in its backoff however slow the host is.
async fn store_the_second_first(
    daemon: &KernelDaemon,
    (role, second): (&str, &str),
    links: impl Fn(&Value) -> Value,
) {
    offer_on(daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    fail_the_next_call(daemon).await;
    kernel::test_clock::step(-MINUTE_MS);
    offer_on(daemon, PI_SESSION, ("typed-2", role, second)).await;
    extract_on(daemon, PI_SESSION, links).await;
    assert_eq!(
        (
            stored_of(daemon, FIRST).await,
            stored_of(daemon, second).await
        ),
        (0, 1),
        "the second message is stored and the first waits"
    );
    kernel::test_clock::step(MINUTE_MS + PAST_THE_BACKOFF_MS);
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

/// Names the first offered memory as the one replaced.
fn replaces(offered: &Value) -> Value {
    json!({"replaces": offered[0]["id"]})
}

/// The offered memories of a prompt in their order, each by its text and its `can_replace`.
fn offered(prompt: &Value) -> Vec<(&str, bool)> {
    prompt["existing_memories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["content"].as_str().unwrap(),
                row["can_replace"].as_bool().unwrap(),
            )
        })
        .collect()
}

/// The clock is set back a minute between the two messages, so the correction carries the earlier stamp. A rule that
/// orders the two by a stamp takes the replacement.
///
/// An assistant's report is stored ahead of both and offered beside the correction. A rule that reads the queue only
/// where every offered row is a statement of the user takes the replacement.
#[tokio::test]
async fn a_correction_outlives_the_late_extraction_behind_a_clock_set_back() {
    if ran_in_a_child("a_correction_outlives_the_late_extraction_behind_a_clock_set_back") {
        return;
    }
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("typed-0", "assistant", REPORT)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    store_the_second_first(&daemon, ("user", CORRECTION), no_links).await;
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    assert_eq!(
        offered(&prompt),
        [
            (&*format!("User stated: {CORRECTION}"), true),
            (&*format!("Assistant reported: {REPORT}"), true),
        ],
        "{prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await,
            stored_of(&daemon, REPORT).await
        ),
        (1, 1, 1),
        "the correction is served, and the report beside it stays"
    );
    assert_the_correction_stands(&daemon).await;
    assert_drained(&daemon, 3).await;
    daemon.shutdown().await;
}

/// The correction is stored under the user's label for explicit search alone, as a request of its own turn. A rule
/// over the statements that are delivered unasked takes the replacement.
///
/// Three rows are offered beside the correction. Ahead of it stand an older statement of the user, whose message
/// arrived ahead of the batch, and an assistant's report: neither has a place to compare. Behind it stands a second
/// statement typed behind the first. A rule that stops at the first row it cannot place takes the replacement.
#[tokio::test]
async fn a_correction_kept_for_search_alone_is_a_later_statement() {
    if ran_in_a_child("a_correction_kept_for_search_alone_is_a_later_statement") {
        return;
    }
    /// Delivered unasked and sharing a word with the first statement, so it is offered first.
    const OLDER: &str = "The staging database is Postgres.";
    /// The words the correction shares with the first statement, in fewer words, so it is offered ahead of the
    /// correction.
    const SHORT_REPORT: &str = "The staging server port is 4321.";
    /// Two of those words, so it is offered behind the correction.
    const FOLLOWING: &str = "The staging server restarts nightly.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-0", "user", OLDER)).await;
    offer_on(&daemon, PI_SESSION, ("reported", "assistant", SHORT_REPORT)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    offer_on(&daemon, opencode, ("typed-3", "user", FOLLOWING)).await;
    extract_on(&daemon, opencode, |_| json!({"lifetime": "request"})).await;
    assert_eq!(
        (
            stored_of(&daemon, CORRECTION).await,
            delivered_of(&daemon, CORRECTION).await
        ),
        (1, 0),
        "the correction is stored for search alone"
    );
    let correction = |offered: &Value| json!({"replaces": offered[2]["id"]});
    let prompt = extract_on(&daemon, PI_SESSION, correction).await;
    assert_eq!(
        offered(&prompt),
        [
            (&*format!("User stated: {OLDER}"), true),
            (&*format!("Assistant reported: {SHORT_REPORT}"), true),
            (&*format!("User stated: {CORRECTION}"), true),
            (&*format!("User stated: {FOLLOWING}"), true),
        ],
        "the correction is offered behind two rows with no place and ahead of a later statement: {prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (1, 1)
    );
    assert_eq!(delivered_of(&daemon, FIRST).await, 0);
    let (correction, _) = record_of(&daemon, CORRECTION).await;
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(
        record["typed_before"], correction,
        "the record names the one of the two later statements that the answer named"
    );
    daemon.shutdown().await;
}

/// Three messages in the order they are typed: the first in Pi, the second in OpenCode, the third in Pi. The second
/// is stored first, and one batch then holds the first and the third, each naming it. The third typed replaces it
/// and the first does not. A rule that compares the batch's earliest source for both keeps the third for search.
///
/// A batch lists its messages as they arrived, also with the clock set back ahead of the third message. A rule that
/// orders the queue by a stamp takes the third for the first then, and keeps it for search.
#[tokio::test]
async fn a_third_statement_replaces_the_correction_that_the_first_leaves_in_place() {
    if ran_in_a_child("a_third_statement_replaces_the_correction_that_the_first_leaves_in_place") {
        return;
    }
    const THIRD: &str = "Use port 6000 for the staging server, not 5000.";
    for step_ms in [0, -MINUTE_MS] {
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
            [FIRST, THIRD],
            "one batch holds the two: {prompt}"
        );
        assert_eq!(
            prompt["existing_memories"][0]["can_replace"], true,
            "the offer is the one of any statement: {prompt}"
        );
        assert_eq!(
            (
                stored_of(&daemon, FIRST).await,
                stored_of(&daemon, CORRECTION).await,
                stored_of(&daemon, THIRD).await
            ),
            (1, 0, 1),
            "the third statement replaced the second, and the first is kept"
        );
        assert_eq!(
            (
                delivered_of(&daemon, FIRST).await,
                delivered_of(&daemon, THIRD).await
            ),
            (0, 1),
            "the third statement alone is served"
        );
        assert_drained(&daemon, 3).await;
        daemon.shutdown().await;
    }
}

/// A message queued again under its id with other words holds two places in the queue, one on each side of the
/// first statement. Its last place counts. A rule that reads the first one takes the replacement. The answer names the
/// correction for an unrelated statement of the batch as well: the two share no content word, so that link is dropped
/// and the statement is delivered.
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
        (Some(2), &json!(true)),
        "the batch holds both messages that arrived ahead of it: {prompt}"
    );
    assert_eq!(
        (
            stored_of(&daemon, OTHER).await,
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (1, 1, 1)
    );
    assert_eq!(
        delivered_of(&daemon, OTHER).await,
        1,
        "the answer named the later statement for this one as well, and the two share no word"
    );
    assert_the_correction_stands(&daemon).await;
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
    const BETWEEN: &str = "The staging server restarts nightly.";
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("edited", "user", FIRST)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", BETWEEN)).await;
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
            stored_of(&daemon, BETWEEN).await,
            stored_of(&daemon, FIRST).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (1, 0, 1)
    );
    assert_eq!(
        delivered_of(&daemon, BETWEEN).await,
        0,
        "it shares a word with the edited message, which the answer named for it and which counts as typed behind it"
    );
    assert_eq!(delivered_of(&daemon, CORRECTION).await, 1);
    daemon.shutdown().await;
}

/// A user's statement replaces an assistant's report of a later message, and words that the user relays in a later
/// message. Neither is stored under the user's label. A rule over every memory capture wrote keeps the first statement
/// for search in both cases, and a rule over every message of the user's does so beside the relayed words.
#[tokio::test]
async fn a_statement_replaces_a_later_assistants_report() {
    if ran_in_a_child("a_statement_replaces_a_later_assistants_report") {
        return;
    }
    let relayed = |_: &Value| json!({"speaker": "other"});
    for (role, label, links) in [
        (
            "assistant",
            "Assistant reported",
            &no_links as &dyn Fn(&Value) -> Value,
        ),
        ("user", "Relayed text", &relayed),
    ] {
        let daemon = start().await;
        store_the_second_first(&daemon, (role, REPORT), links).await;
        let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
        assert_eq!(
            offered(&prompt),
            [(&*format!("{label}: {REPORT}"), true)],
            "{prompt}"
        );
        assert_eq!(
            (
                stored_of(&daemon, FIRST).await,
                stored_of(&daemon, REPORT).await
            ),
            (1, 0),
            "{label}: the user's statement replaced it"
        );
        daemon.shutdown().await;
    }
}

/// The links of the earlier statement that are released with its fact stored: a contest the model names itself, which
/// leaves the statement delivered, and a replacement of another category, which keeps it for search. Neither leaves a
/// contest on the later statement. The same contest named in typed order is the control: it is recorded.
///
/// An assistant's message that arrived ahead of the correction contests it no more than the user's does, also where its
/// answer names the correction as replaced, which is read as a contest; it is no statement of the user, so its record
/// names none that it was typed before. A rule that counts the user's messages alone as ahead of a statement records that
/// contest. The control of both is the same message arriving behind the correction.
#[tokio::test]
async fn a_later_statement_takes_no_contest_from_an_earlier_message() {
    if ran_in_a_child("a_later_statement_takes_no_contest_from_an_earlier_message") {
        return;
    }
    let contests = |offered: &Value| json!({"contests": [offered[0]["id"]]});
    for (links, named, delivered) in [
        (
            &contests as &dyn Fn(&Value) -> Value,
            "a contest of its own",
            1,
        ),
        (
            &|offered| json!({"category": "CONFIG_VALUES", "replaces": offered[0]["id"]}),
            "a replacement of another category",
            0,
        ),
    ] {
        let daemon = start().await;
        store_the_second_first(&daemon, ("user", CORRECTION), no_links).await;
        let prompt = extract_on(&daemon, PI_SESSION, links).await;
        assert_eq!(
            prompt["existing_memories"][0]["can_replace"], true,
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
        assert_eq!(delivered_of(&daemon, FIRST).await, delivered, "{named}");
        daemon.shutdown().await;
    }

    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, PI_SESSION, contests).await;
    assert_eq!(stored_of(&daemon, "contested_by").await, 1);
    daemon.shutdown().await;

    for (links, ahead, recorded) in [
        (&contests as &dyn Fn(&Value) -> Value, true, 0),
        (&contests, false, 1),
        (&replaces, true, 0),
        (&replaces, false, 1),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        let observed = ("observed", "assistant", FIRST);
        if ahead {
            offer_on(&daemon, PI_SESSION, observed).await;
        }
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        if !ahead {
            offer_on(&daemon, PI_SESSION, observed).await;
        }
        let prompt = extract_on(&daemon, PI_SESSION, links).await;
        assert_eq!(
            (
                &prompt["existing_memories"][0]["can_replace"],
                stored_of(&daemon, FIRST).await,
                stored_of(&daemon, "contested_by").await,
                stored_of(&daemon, "typed_before").await
            ),
            (&json!(true), 1, recorded, 0),
            "the assistant's message arrived ahead of the correction ({ahead}): {prompt}"
        );
        daemon.shutdown().await;
    }
}

/// The correction takes none of the four contests that a statement may record: four older statements that the answer
/// names behind it are each contested.
#[tokio::test]
async fn a_later_statement_takes_no_place_of_a_contest() {
    if ran_in_a_child("a_later_statement_takes_no_place_of_a_contest") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    for (id, day) in ["Monday", "Tuesday", "Thursday", "Friday"]
        .iter()
        .enumerate()
    {
        let older = format!("The staging server restarts on {day}.");
        offer_on(&daemon, opencode, (&format!("older-{id}"), "user", &older)).await;
    }
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let every = |offered: &Value| {
        let rows = offered.as_array().unwrap();
        assert_eq!(rows.len(), 5, "{offered}");
        assert!(rows[0]["content"].as_str().unwrap().contains(CORRECTION));
        json!({"contests": rows.iter().map(|row| &row["id"]).collect::<Vec<_>>()})
    };
    extract_on(&daemon, PI_SESSION, every).await;
    assert_eq!(stored_of(&daemon, "contested_by").await, 4);
    let (_, record) = record_of(&daemon, CORRECTION).await;
    assert_eq!(record.get("contested_by"), None, "{record}");
    daemon.shutdown().await;
}

/// The control: a statement and then its correction, extracted in the order they are typed. The correction
/// replaces the statement. Two messages stand behind the correction, one under the statement's message id in another
/// session and one in the statement's session under another id. A rule that finds a statement's place by one of the
/// two alone keeps the correction for search.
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
/// statement replaces the correction, as it did ahead of the rule. A newer plan stands so too: the earlier plan
/// supersedes it, and the newer one is on no surface.
#[tokio::test]
async fn a_statement_whose_queue_row_is_gone_stays_replaceable() {
    if ran_in_a_child("a_statement_whose_queue_row_is_gone_stays_replaceable") {
        return;
    }
    for (first, later, class) in [
        (FIRST, CORRECTION, json!({})),
        (PLAN, OTHER_PLAN, json!({"lifetime": "current_work"})),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", first)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", later)).await;
        extract_on(&daemon, opencode, |_| class.clone()).await;
        let deleted = daemon
            .call_on(
                opencode.0,
                json!({"method": "session.delete", "session_id": SECOND}),
            )
            .await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        assert_eq!(stored_of(&daemon, later).await, 1);
        let prompt = extract_on(&daemon, PI_SESSION, |offered| {
            let mut links = class.clone();
            links["replaces"] = offered[0]["id"].clone();
            links
        })
        .await;
        assert_eq!(
            prompt["existing_memories"][0]["can_replace"], true,
            "{prompt}"
        );
        assert_eq!(
            (
                delivered_of(&daemon, first).await,
                stored_of(&daemon, later).await
            ),
            (1, 0)
        );
        daemon.shutdown().await;
    }
}

/// A rule that capture stored before its record named the session. The queue holds a row under the message id that the
/// record names, behind the first statement. A rule that finds the message by its id alone keeps the stored one. So does
/// one that reads the session and the message out of a record that is not capture's, the second case. An assistant's
/// report of a message behind the first statement stands beside it and is retired as a further copy.
#[tokio::test]
async fn a_rule_whose_record_names_no_session_is_replaced() {
    if ran_in_a_child("a_rule_whose_record_names_no_session_is_replaced") {
        return;
    }
    for record in [
        json!({"source": "memory_capture", "message": "typed-2"}),
        json!({"source": "another", "session": SECOND, "message": "typed-2"}),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        offer_on(&daemon, opencode, ("reported", "assistant", REPORT)).await;
        extract_on(&daemon, opencode, no_links).await;
        let stored = memories_of(&daemon, "explicit_search", REPORT).await;
        let scope = stored[0]["scope_id"].as_str().unwrap();
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        let summary = format!("User stated: {CORRECTION}");
        let mut rule = memory_decision_spec("mem-rule", scope, "PROJECT_RULES", &summary);
        rule.source_id = "memory_capture".to_owned();
        rule.source_kind = "assistant".to_owned();
        rule.payload.rationale = record.to_string();
        daemon
            .store()
            .commit(intent("rule"), |envelope| {
                envelope.insert_decision(rule.clone())?;
                verify_decision(envelope, "mem-rule")?;
                Ok(String::new())
            })
            .unwrap();
        let both = |offered: &Value| json!({"replaces": offered[0]["id"], "also_replaces": [offered[1]["id"]]});
        let prompt = extract_on(&daemon, PI_SESSION, both).await;
        assert_eq!(
            offered(&prompt),
            [
                (&*summary, true),
                (&*format!("Assistant reported: {REPORT}"), true)
            ]
        );
        assert_eq!(
            (
                delivered_of(&daemon, FIRST).await,
                stored_of(&daemon, CORRECTION).await,
                stored_of(&daemon, REPORT).await
            ),
            (1, 0, 0)
        );
        daemon.shutdown().await;
    }
}

/// A late statement that names no target is delivered beside a later rule that shares a word with it, and adds nothing
/// where the later rule is its own sentence with the closing mark. A rule that links the two by their words keeps the
/// first for search, and one that compares their texts stores the second.
#[tokio::test]
async fn a_late_statement_that_names_no_target_is_stored_as_any_other() {
    if ran_in_a_child("a_late_statement_that_names_no_target_is_stored_as_any_other") {
        return;
    }
    const UNRELATED: &str = "The staging database is Postgres.";
    for (later, late) in [
        (UNRELATED, FIRST),
        (FIRST, FIRST.strip_suffix('.').unwrap()),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", late)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", later)).await;
        extract_on(&daemon, opencode, no_links).await;
        let prompt = extract_on(&daemon, PI_SESSION, no_links).await;
        assert_eq!(
            offered(&prompt),
            [(&*format!("User stated: {later}"), true)]
        );
        assert_eq!(
            (
                delivered_of(&daemon, late).await,
                delivered_of(&daemon, later).await
            ),
            (1, 1),
            "{late}"
        );
        assert_eq!(stored_of(&daemon, late).await, 1, "{late}");
        assert_eq!(stored_of(&daemon, "typed_before").await, 0, "{late}");
        daemon.shutdown().await;
    }
}

/// A model that writes the record's member itself. The member reads as absent, so the statement is delivered and its
/// record names no rule.
#[tokio::test]
async fn an_answer_does_not_name_the_rule_a_statement_was_typed_before() {
    if ran_in_a_child("an_answer_does_not_name_the_rule_a_statement_was_typed_before") {
        return;
    }
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    extract_on(&daemon, PI_SESSION, |_| json!({"typed_before": "mem_rule"})).await;
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(record.get("typed_before"), None, "{record}");
    assert_eq!(delivered_of(&daemon, FIRST).await, 1);
    daemon.shutdown().await;
}

/// The first statement replaces an older one, and the model names the correction as one more copy of the old value. The
/// replacement is taken in typed order, and the correction leaves its list with no contest. With the two the other way
/// round, and the older one named as the copy of the words as well, the first statement is kept for search and the
/// older one stays as it is. A rule that takes the further target for the released one retires it, and one that keeps
/// the copy stores the first statement nowhere.
#[tokio::test]
async fn a_later_statement_leaves_the_further_targets_of_a_replacement() {
    if ran_in_a_child("a_later_statement_leaves_the_further_targets_of_a_replacement") {
        return;
    }
    const OLDER: &str = "Use port 1234 for the staging server.";
    let id = |offered: &Value, text: &str| {
        let rows = offered.as_array().unwrap();
        let row = rows
            .iter()
            .find(|row| row["content"].as_str().unwrap().contains(text));
        row.unwrap()["id"].clone()
    };
    let further = |offered: &Value| json!({"replaces": id(offered, OLDER), "also_replaces": [id(offered, CORRECTION)]});
    let named = |offered: &Value| {
        json!({"replaces": id(offered, CORRECTION), "also_replaces": [id(offered, OLDER)],
            "duplicate_of": id(offered, OLDER)})
    };
    for (links, older, delivered) in [(&further as &dyn Fn(&Value) -> Value, 0, 1), (&named, 1, 0)]
    {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-0", "user", OLDER)).await;
        extract_on(&daemon, PI_SESSION, no_links).await;
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        extract_on(&daemon, PI_SESSION, links).await;
        assert_eq!(
            (
                delivered_of(&daemon, OLDER).await,
                stored_of(&daemon, FIRST).await,
                delivered_of(&daemon, FIRST).await,
                delivered_of(&daemon, CORRECTION).await,
                stored_of(&daemon, "contested_by").await
            ),
            (older, 1, delivered, 1, 0)
        );
        daemon.shutdown().await;
    }
}

/// The answer gives the late words once with the replacement and a contest of an older rule, and beside that with other
/// members, in either order: no link, another category, the correction as their copy, or one or two older rules as
/// replaced. They are stored for search, once for each category, and change nothing. A rule that lets another entry
/// decide the class delivers them, one that joins a category alone delivers the second, one that keeps the copy stores
/// them nowhere, and one that clears the older rules behind the join stores them twice. Where the words are a clause, a
/// rule that widens the entry with no link delivers their sentence, and where they are the sentence, so does one that
/// compares the entries ahead of the widening alone.
#[tokio::test]
async fn the_late_words_are_kept_for_search_whatever_else_the_answer_says_of_them() {
    if ran_in_a_child("the_late_words_are_kept_for_search_whatever_else_the_answer_says_of_them") {
        return;
    }
    const OLDER: [&str; 2] = [
        "The staging server restarts nightly.",
        "The staging server restarts nightly on Sundays.",
    ];
    const SENTENCE: &str = "From now on, use port 4321 for the staging server.";
    const CLAUSE: &str = "use port 4321 for the staging server";
    /// The entries beside the late one, for the offered memories.
    type Others = fn(&Value) -> Vec<Value>;
    let others: [(&str, &str, Others); 9] = [
        (FIRST, FIRST, |_| vec![json!({})]),
        (FIRST, FIRST, |_| vec![json!({"lifetime": "lasting"})]),
        (SENTENCE, CLAUSE, |_| vec![json!({})]),
        (SENTENCE, SENTENCE, |_| vec![json!({"quote": CLAUSE})]),
        (FIRST, FIRST, |_| vec![json!({"category": "CONFIG_VALUES"})]),
        (FIRST, FIRST, |offered| {
            vec![json!({"duplicate_of": offered[0]["id"]})]
        }),
        (FIRST, FIRST, |offered| {
            vec![json!({"replaces": offered[1]["id"]})]
        }),
        (FIRST, FIRST, |offered| {
            vec![json!({"replaces": offered[1]["id"], "also_replaces": [offered[2]["id"]]})]
        }),
        (FIRST, FIRST, |offered| {
            vec![
                json!({"replaces": offered[1]["id"]}),
                json!({"replaces": offered[2]["id"]}),
            ]
        }),
    ];
    for (typed, words, others, is_last) in (others.iter())
        .flat_map(|&(typed, words, others)| [false, true].map(|last| (typed, words, others, last)))
    {
        let links = |offered: &Value| {
            let mut entries = others(offered);
            let late = json!({"replaces": offered[0]["id"], "contests": [offered[1]["id"]]});
            entries.insert(if is_last { entries.len() } else { 0 }, late);
            for (at, entry) in entries.iter_mut().enumerate() {
                entry["content"] = json!(format!("entry {at}"));
                if entry["quote"].is_null() {
                    entry["quote"] = json!(words);
                }
            }
            json!(entries)
        };
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        for (id, older) in ["older-1", "older-2"].into_iter().zip(OLDER) {
            offer_on(&daemon, PI_SESSION, (id, "user", older)).await;
        }
        extract_on(&daemon, PI_SESSION, no_links).await;
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", typed)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        let prompt = extract_on(&daemon, PI_SESSION, links).await;
        assert_eq!(offered(&prompt).len(), 3, "{prompt}");
        assert!(offered(&prompt)[0].0.contains(CORRECTION), "{prompt}");
        let answer = links(&prompt["existing_memories"]);
        let categories: &[&str] = if answer.to_string().contains("CONFIG_VALUES") {
            &["CONFIG_VALUES", "PROJECT_RULES"]
        } else {
            &["PROJECT_RULES"]
        };
        assert_kept_for_search(&daemon, words, categories).await;
        assert_eq!(
            (
                stored_of(&daemon, "typed_before").await,
                stored_of(&daemon, "").await,
                delivered_of(&daemon, CORRECTION).await,
                delivered_of(&daemon, OLDER[0]).await,
                delivered_of(&daemon, OLDER[1]).await,
                stored_of(&daemon, "contested_by").await
            ),
            (categories.len(), 3 + categories.len(), 1, 1, 1, 0),
            "{answer}"
        );
        daemon.shutdown().await;
    }
}

/// A late message holds a second statement, for which the answer names no target: in a sentence of its own, and in a
/// clause of the sentence that holds the first. It is delivered, the clause as its whole sentence, which holds the
/// late clause too: the two stand in one sentence, and the user's rule is not lost for that. A rule over the whole
/// message keeps it for search, and so does one that makes the late clause longer.
#[tokio::test]
async fn another_statement_of_the_late_message_is_delivered() {
    if ran_in_a_child("another_statement_of_the_late_message_is_delivered") {
        return;
    }
    let clauses = "Use port 4321 for the staging server and always run the linter before a commit.";
    for (typed, late, other, delivered, late_delivered) in [
        (&*format!("{FIRST} {OTHER}"), FIRST, OTHER, OTHER, 0),
        (
            clauses,
            "Use port 4321 for the staging server",
            "always run the linter before a commit",
            clauses,
            1,
        ),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", typed)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        let links = |offered: &Value| {
            json!([
                {"content": "port", "quote": late, "replaces": offered[0]["id"]},
                {"content": "linter", "quote": other},
            ])
        };
        extract_on(&daemon, PI_SESSION, links).await;
        assert_eq!(delivered_of(&daemon, delivered).await, 1, "{typed}");
        assert_eq!(delivered_of(&daemon, late).await, late_delivered, "{typed}");
        assert_eq!(delivered_of(&daemon, CORRECTION).await, 1, "{typed}");
        let (_, record) = record_of(&daemon, "typed_before").await;
        assert_eq!(record["quote"], late);
        daemon.shutdown().await;
    }
}

/// The two requests that read a user's message ahead of its extraction. Where the change reading names the correction as
/// replaced and the extraction gives the same words with no link, or where the extraction names it and the statement
/// reading gives the same words under another category, the words are stored once, for search. A second statement of the
/// message that the statement reading names beside them is delivered.
#[tokio::test]
async fn the_late_words_are_kept_for_search_whatever_a_reading_says_of_them() {
    let readings = json!({"statement_reading": {"enabled": true, "changes": true}});
    if ran_in_a_child_with(
        "the_late_words_are_kept_for_search_whatever_a_reading_says_of_them",
        readings,
    ) {
        return;
    }
    let statement = |quote: &str| {
        json!({"statements": [
            {"quote": quote, "holds": "lasting", "speaker": "user", "category": "CONFIG_VALUES"}]})
    };
    let no_statement = json!({"statements": []});
    let no_change = json!({"changes": []});
    let change = json!({"changes": [
        {"quote": FIRST, "changes": "s1", "how": "replaces", "speaker": "user", "sure": true}]});
    let unlinked = |_: &Value| json!({"quote": FIRST});
    let late = |offered: &Value| json!({"quote": FIRST, "replaces": offered[0]["id"]});
    let both = format!("{FIRST} {OTHER}");
    for (typed, statements, changes, links, delivered) in [
        (
            FIRST,
            &no_statement,
            &change,
            &unlinked as &dyn Fn(&Value) -> Value,
            0,
        ),
        (FIRST, &statement(FIRST), &no_change, &late, 0),
        (&both, &statement(OTHER), &no_change, &late, 1),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", typed)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        answer_on(&daemon, opencode, |_, _| no_statement.clone()).await;
        extract_on(&daemon, opencode, no_links).await;
        answer_on(&daemon, PI_SESSION, |_, _| statements.clone()).await;
        let asked = answer_on(&daemon, PI_SESSION, |_, _| changes.clone()).await;
        assert!(asked.to_string().contains(CORRECTION), "{asked}");
        extract_on(&daemon, PI_SESSION, links).await;
        assert_eq!(stored_of(&daemon, FIRST).await, 1);
        assert_eq!(delivered_of(&daemon, OTHER).await, delivered);
        assert_the_correction_stands(&daemon).await;
        let (_, record) = record_of(&daemon, FIRST).await;
        let named_by_the_change = *changes == change;
        assert_eq!(
            record["stands_alone"] == true,
            named_by_the_change,
            "{record}"
        );
        daemon.shutdown().await;
    }
}

/// What the statement reading names beside the late words, for a message in which they stand near it. Its statement is
/// delivered without the late words: a lead that holds them is left out, and the words themselves are held back also
/// where a space stands ahead of their closing mark. Words of the late quotation that the user typed at a second place
/// too are a statement of their own there and are delivered.
///
/// The last three rows have the late words as a sentence and as a clause of it. Words that the reading names inside the
/// late sentence are held back, and so is a lead that is the sentence around the late clause or a clause inside the late
/// sentence. A rule that asks whether the late words stand inside the reading's delivers the first, and one that compares
/// a lead with the late words one way round shows one of the two leads.
#[tokio::test]
async fn a_reading_beside_the_late_words_does_not_bring_them_into_the_block() {
    let readings = json!({"statement_reading": {"enabled": true}});
    if ran_in_a_child_with(
        "a_reading_beside_the_late_words_does_not_bring_them_into_the_block",
        readings,
    ) {
        return;
    }
    const SPACED: &str = "Use port 4321 for the staging server .";
    const TWICE: &str = "run the linter before a commit";
    const SENTENCE: &str = "From now on, use port 4321 for the staging server.";
    const CLAUSE: &str = "use port 4321 for the staging server";
    let led = format!("{FIRST} {OTHER}");
    let spaced = format!("{SPACED} {OTHER}");
    let late_twice = format!("On port 4321 of the staging server, {TWICE}.");
    let twice = format!("{late_twice}\n\n{TWICE}");
    let inside = format!("{SENTENCE} {OTHER}");
    for (typed, late, named, lead, delivered) in [
        (&led, FIRST, OTHER, Some(FIRST), true),
        (
            &spaced,
            "Use port 4321 for the staging server",
            SPACED,
            None,
            false,
        ),
        (&twice, &late_twice, TWICE, None, true),
        (&inside, SENTENCE, CLAUSE, None, false),
        (&inside, CLAUSE, OTHER, Some(SENTENCE), true),
        (&inside, SENTENCE, OTHER, Some(CLAUSE), true),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", typed)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        answer_on(&daemon, opencode, |_, _| json!({"statements": []})).await;
        extract_on(&daemon, opencode, no_links).await;
        let mut statement = json!({"quote": named, "holds": "lasting", "speaker": "user", "category": "CONFIG_VALUES"});
        if let Some(lead) = lead {
            statement["lead"] = json!(lead);
        }
        answer_on(
            &daemon,
            PI_SESSION,
            |_, _| json!({"statements": [statement]}),
        )
        .await;
        let links =
            |offered: &Value| json!({"content": late, "quote": late, "replaces": offered[0]["id"]});
        extract_on(&daemon, PI_SESSION, links).await;
        let block = next_block(&daemon).await;
        let case = format!("{typed}, late {late}, lead {lead:?}");
        assert_eq!(block.contains(named), delivered, "{case}: {block}");
        assert!(!block.contains("port 4321"), "{case}: {block}");
        assert!(block.contains(CORRECTION), "{case}: {block}");
        assert_eq!(stored_of(&daemon, "typed_before").await, 1, "{case}");
        daemon.shutdown().await;
    }
}

/// Gives the next extraction work an answer that holds no JSON, `times` times, each time past the backoff.
async fn leave_unread(daemon: &KernelDaemon, times: usize) {
    for _ in 0..times {
        let work = next(daemon).await;
        let unread = json!({"method": "memory.capture.submit", "session_id": SESSION,
            "lease": work["lease"], "model": work["model"], "output": "no answer"});
        daemon.call(unread).await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
}

/// The user states the first rule, says it again in a message that waits, and corrects it. The answer for the waiting
/// message names the correction, so its words are kept for search and repeat nothing. The first rule holds the same
/// words and is served: a mark of the kept words as its copy makes a plan that the commit refuses, and the message
/// fails. It settles with no new row, also where two answers for it could not be read: its request then offers no
/// memory, and the words are a copy of the first rule.
#[tokio::test]
async fn late_words_that_a_served_statement_holds_settle_behind_two_failures_too() {
    if ran_in_a_child("late_words_that_a_served_statement_holds_settle_behind_two_failures_too") {
        return;
    }
    for unread in [0, 2] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, opencode, ("typed-1", "user", FIRST)).await;
        extract_on(&daemon, opencode, no_links).await;
        offer_on(&daemon, PI_SESSION, ("repeat", "user", FIRST)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        leave_unread(&daemon, unread).await;
        extract_on(&daemon, PI_SESSION, |offered| match unread {
            2 => json!({}),
            _ => json!({"replaces": offered_id(offered, CORRECTION)}),
        })
        .await;
        let first = memories_of(&daemon, "explicit_search", FIRST).await;
        assert_eq!(first.len(), 1, "{unread}: {first:?}");
        assert_eq!(delivered_of(&daemon, FIRST).await, 1, "{unread}");
        assert_eq!(delivered_of(&daemon, CORRECTION).await, 1, "{unread}");
        assert_drained(&daemon, 3).await;
        daemon.shutdown().await;
    }
}

/// A repeat of the correction names it under `duplicate_of` once a report contests it. Typed ahead of the correction,
/// the repeat leaves the contest, also where two answers for it could not be read: its request then offers no memory,
/// and the daemon links the repeat by its words. Typed behind the correction it settles the contest, the control.
#[tokio::test]
async fn a_repeat_typed_before_a_contested_statement_settles_no_contest() {
    if ran_in_a_child("a_repeat_typed_before_a_contested_statement_settles_no_contest") {
        return;
    }
    let contests = |offered: &Value| json!({"contests": [offered[0]["id"]]});
    for (ahead, unread, contested) in [(true, 0, 1), (true, 2, 1), (false, 0, 0), (false, 2, 0)] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        let repeat = ("repeat", "user", CORRECTION);
        if ahead {
            offer_on(&daemon, PI_SESSION, repeat).await;
        }
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        offer_on(&daemon, opencode, ("observed", "assistant", REPORT)).await;
        extract_on(&daemon, opencode, contests).await;
        assert_eq!(stored_of(&daemon, "contested_by").await, 1);
        if !ahead {
            offer_on(&daemon, PI_SESSION, repeat).await;
        }
        leave_unread(&daemon, unread).await;
        extract_on(&daemon, PI_SESSION, |offered| {
            let rows = offered.as_array().unwrap();
            if unread == 2 {
                assert_eq!(rows.len(), 0, "{offered}");
                return json!({});
            }
            let contested = rows.iter().find(|row| row["contested"] == true);
            json!({"duplicate_of": contested.expect("the contested correction is offered")["id"]})
        })
        .await;
        assert_eq!(
            (
                stored_of(&daemon, CORRECTION).await,
                stored_of(&daemon, "contested_by").await
            ),
            (1, contested),
            "typed ahead of the statement: {ahead}; answers that could not be read: {unread}"
        );
        daemon.shutdown().await;
    }
}

/// The row that the session review writes for a user's sentence, whose record names the sentence's message as capture's
/// does. The statement read late names it as replaced and is kept for search.
#[tokio::test]
async fn a_statement_that_the_session_review_stored_is_a_later_statement() {
    if ran_in_a_child("a_statement_that_the_session_review_stored_is_a_later_statement") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-0", "user", OTHER)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    let stored = memories_of(&daemon, "explicit_search", OTHER).await;
    let scope = stored[0]["scope_id"].as_str().unwrap();
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    let summary = format!("User stated: {CORRECTION}");
    let mut rule = memory_decision_spec("mem-rule", scope, "PROJECT_RULES", &summary);
    rule.source_id = "memory_capture".to_owned();
    rule.source_kind = "assistant".to_owned();
    rule.payload.rationale = json!({"source": "memory_capture", "session": SECOND, "message": "typed-2",
        "quote": CORRECTION, "lifetime": "lasting", "recorded_by": "change_detection", "speaker": "user"})
    .to_string();
    daemon
        .store()
        .commit(intent("rule"), |envelope| {
            envelope.insert_decision(rule.clone())?;
            verify_decision(envelope, "mem-rule")?;
            Ok(String::new())
        })
        .unwrap();
    let prompt = extract_on(&daemon, PI_SESSION, replaces).await;
    assert_eq!(offered(&prompt)[0], (&*summary, true), "{prompt}");
    assert_kept_for_search(&daemon, FIRST, &["PROJECT_RULES"]).await;
    daemon.shutdown().await;
}

/// The correction is queued by a route that names no principal, and the first statement by one that names "alice",
/// whose queue is another. The correction is then no later statement for hers: her statement is stored as any other,
/// though her answer names the correction. The control is the same on a route with no principal. Both hold with the
/// times that the harnesses give the two as well, where her own queue holds no row of the correction, whose record
/// holds a later time than her statement's.
#[tokio::test]
async fn a_message_that_another_principals_route_queued_is_no_later_statement() {
    if ran_in_a_child("a_message_that_another_principals_route_queued_is_no_later_statement") {
        return;
    }
    kernel::test_clock::step(10 * MINUTE_MS);
    let cases = [(Some("alice"), 0), (None, 1)];
    for ((principal, kept), is_timed) in cases
        .into_iter()
        .flat_map(|case| [(case, false), (case, true)])
    {
        let daemon = start().await;
        let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_millis() as i64;
        let typed_at_ms = |minutes: i64| is_timed.then_some(now + minutes * MINUTE_MS);
        let route = RouteHandle {
            channel: 13,
            epoch: 1,
        };
        let mut identity = route_identity(daemon.project(), "pi", "her-session");
        identity.principal = principal.map(str::to_owned);
        assert!(matches!(
            daemon.handler().bind(route, identity).await,
            BindOutcome::Accept
        ));
        let hers = (route, "her-session");
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_at(&daemon, hers, ("typed-1", "user", FIRST), typed_at_ms(1)).await;
        let correction = ("typed-2", "user", CORRECTION);
        offer_at(&daemon, opencode, correction, typed_at_ms(2)).await;
        extract_on(&daemon, opencode, no_links).await;
        let prompt = extract_on(&daemon, hers, replaces).await;
        assert!(offered(&prompt)[0].0.contains(CORRECTION), "{prompt}");
        let read = json!({"method": "kernel.read", "session_id": "her-session",
            "project_root": daemon.project(), "surface": "explicit_search", "gated": false});
        let read = daemon.call_on(route, read).await.to_string();
        assert!(read.contains(FIRST), "{read}");
        assert_eq!(
            read.matches("typed_before").count(),
            kept,
            "{principal:?}, timed: {is_timed}: {read}"
        );
        daemon.shutdown().await;
    }
}

/// The late words are an item of a list, which is no statement of its own, and the answer names the correction as
/// replaced. The item is stored for search as any other, and its record names no rule that it was typed before.
#[tokio::test]
async fn a_late_list_item_names_no_rule_it_was_typed_before() {
    if ran_in_a_child("a_late_list_item_names_no_rule_it_was_typed_before") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    let typed = format!("What the servers use:\n- {FIRST}\n- Port 8080 for production.");
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", &typed)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let item = |offered: &Value| json!({"quote": FIRST, "replaces": offered[0]["id"]});
    extract_on(&daemon, PI_SESSION, item).await;
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(record.get("typed_before"), None, "{record}");
    assert_eq!(
        (
            delivered_of(&daemon, FIRST).await,
            delivered_of(&daemon, CORRECTION).await,
            stored_of(&daemon, "contested_by").await
        ),
        (0, 1, 0)
    );
    daemon.shutdown().await;
}

/// The late sentence names the correction as replaced, a clause of it names an older rule as its copy, and a second
/// message of the batch replaces that older rule. A clause whose copy is replaced is widened to its sentence, which is
/// then stored once, for search.
#[tokio::test]
async fn a_late_clause_whose_copy_is_replaced_stores_its_sentence_once() {
    if ran_in_a_child("a_late_clause_whose_copy_is_replaced_stores_its_sentence_once") {
        return;
    }
    const OLDER: &str = "Use port 4321 for staging.";
    const NEWER: &str = "Use port 7000 for staging, not 4321.";
    const SENTENCE: &str = "From now on, use port 4321 for the staging server.";
    const CLAUSE: &str = "use port 4321 for the staging server";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-0", "user", OLDER)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", SENTENCE)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", NEWER)).await;
    answer_on(&daemon, PI_SESSION, |work, prompt| {
        let id = |text: &str| {
            let rows = prompt["existing_memories"].as_array().unwrap();
            let row = rows
                .iter()
                .find(|row| row["content"].as_str().unwrap().contains(text));
            row.unwrap()["id"].clone()
        };
        let mut answer: Value = serde_json::from_str(&whole_answer(work)).unwrap();
        let late = &mut answer["decisions"][0]["memories"];
        let mut clause = late[0].clone();
        late[0]["replaces"] = id(CORRECTION);
        clause["content"] = json!(CLAUSE);
        clause["quote"] = json!(CLAUSE);
        clause["duplicate_of"] = id(OLDER);
        late.as_array_mut().unwrap().push(clause);
        answer["decisions"][1]["memories"][0]["replaces"] = id(OLDER);
        answer
    })
    .await;
    assert_kept_for_search(&daemon, SENTENCE, &["PROJECT_RULES"]).await;
    assert_eq!(
        (
            stored_of(&daemon, "").await,
            stored_of(&daemon, OLDER).await,
            delivered_of(&daemon, NEWER).await,
            delivered_of(&daemon, CORRECTION).await
        ),
        (3, 0, 1, 1)
    );
    daemon.shutdown().await;
}

/// Two sentences that are quoted apart, in two categories, and stand as one statement: the colon of the first
/// introduces the second. The first names the correction as replaced. They are stored as one row with the joined text.
#[tokio::test]
async fn late_sentences_that_are_joined_are_kept_for_search_as_one() {
    if ran_in_a_child("late_sentences_that_are_joined_are_kept_for_search_as_one") {
        return;
    }
    const SENTENCES: [&str; 2] = [
        "Correction: two ports of the staging server changed.",
        "One is the port of its database.",
    ];
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    let typed = SENTENCES.join(" ");
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", &typed)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let apart = |offered: &Value| {
        json!([
            {"content": SENTENCES[0], "quote": SENTENCES[0], "replaces": offered[0]["id"]},
            {"content": SENTENCES[1], "quote": SENTENCES[1], "category": "CONFIG_VALUES"},
        ])
    };
    extract_on(&daemon, PI_SESSION, apart).await;
    assert_kept_for_search(&daemon, &typed, &["PROJECT_RULES"]).await;
    assert_eq!(stored_of(&daemon, "").await, 2);
    daemon.shutdown().await;
}

/// The late statement stands on a line that reads as a failure's, with a line behind it that completes one. It is stored
/// as the user typed it, and the second line, which may hold what the user would not have stored, is not stored with it.
#[tokio::test]
async fn a_late_statement_is_stored_without_the_failure_it_introduces() {
    if ran_in_a_child("a_late_statement_is_stored_without_the_failure_it_introduces") {
        return;
    }
    const LATE: &str = "Error: use port 4321 for the staging server.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    let typed = format!("{LATE}\nat startup the address was already in use");
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", &typed)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let late =
        |offered: &Value| json!({"content": LATE, "quote": LATE, "replaces": offered[0]["id"]});
    extract_on(&daemon, PI_SESSION, late).await;
    assert_kept_for_search(&daemon, LATE, &["PROJECT_RULES"]).await;
    assert_eq!(stored_of(&daemon, "already in use").await, 0);
    daemon.shutdown().await;
}

/// The order is the queue's as the answer comes in. While the model answers for the first statement, the message of the
/// stored correction is queued again with other words, so the user stands by it behind the first statement. A rule that
/// reads the order when the work is handed out takes the replacement. The other way round, the session of a correction
/// that was typed behind the first statement is deleted meanwhile: no order is left, and it is replaced.
#[tokio::test]
async fn a_message_queued_while_the_model_answers_counts() {
    if ran_in_a_child("a_message_queued_while_the_model_answers_counts") {
        return;
    }
    for is_deleted in [false, true] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        if is_deleted {
            offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        }
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        if !is_deleted {
            offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        }
        let work = next(&daemon).await;
        if is_deleted {
            let delete = json!({"method": "session.delete", "session_id": SECOND});
            let deleted = daemon.call_on(opencode.0, delete).await;
            assert_eq!(deleted["ok"], true, "{deleted}");
        } else {
            let again = format!("{CORRECTION} {OTHER}");
            offer_on(&daemon, opencode, ("typed-2", "user", &again)).await;
        }
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
        answer["decisions"][0]["memories"][0]["replaces"] =
            prompt["existing_memories"][0]["id"].clone();
        let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": answer.to_string()}),
        )
        .await;
        assert_eq!(settled["state"], "processed", "{settled}");
        if is_deleted {
            assert_eq!(delivered_of(&daemon, FIRST).await, 1);
            assert_eq!(stored_of(&daemon, CORRECTION).await, 0);
        } else {
            assert_the_correction_stands(&daemon).await;
        }
        daemon.shutdown().await;
    }
}

/// The user rejects the correction while the model answers for the first statement, which the answer then keeps for
/// search on the correction's word. The plan takes nothing, and the next extraction stores the statement as any other:
/// a rule that stores it behind the rejection leaves the session with neither.
#[tokio::test]
async fn a_statement_is_delivered_where_its_later_rule_is_rejected_meanwhile() {
    if ran_in_a_child("a_statement_is_delivered_where_its_later_rule_is_rejected_meanwhile") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let (correction, _) = record_of(&daemon, CORRECTION).await;
    let work = next(&daemon).await;
    mark(&daemon, "explicit_reject", &correction).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
    answer["decisions"][0]["memories"][0]["replaces"] =
        prompt["existing_memories"][0]["id"].clone();
    daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(stored_of(&daemon, FIRST).await, 0);
    kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    let prompt = extract_on(&daemon, PI_SESSION, no_links).await;
    assert_eq!(offered(&prompt), [], "{prompt}");
    assert_eq!(delivered_of(&daemon, FIRST).await, 1);
    daemon.shutdown().await;
}

/// The user marks a stored memory.
async fn mark(daemon: &KernelDaemon, event: &str, memory: &Value) {
    let mut operation = json!({"op": "disposition", "object_id": memory, "event": event});
    if event == "mark_disputed" {
        operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": "a".repeat(40)});
    }
    let mut request = commit_request(daemon.project(), event, event, vec![operation]);
    request["source_kind"] = json!("user");
    request["intent"]["actor"] = json!("user:pi");
    request["intent"]["cause"] = json!("/eidnara-memory-mark");
    let marked = daemon.call(request).await;
    assert_eq!(marked["state"]["kind"], "available", "{marked}");
}

/// The contested correction is marked stale or disputed, ahead of the request for the repeat that the user typed before
/// it or while the model answers. The Kernel then serves no approved statement of these words. A repeat without the
/// closing mark is written beside it, for search, and names it; a word-for-word one, with the mark, writes nothing. No
/// repeat settles the contest or is recorded as an approved statement.
#[tokio::test]
async fn an_earlier_repeat_of_a_stale_contested_statement_is_stored_for_search() {
    if ran_in_a_child("an_earlier_repeat_of_a_stale_contested_statement_is_stored_for_search") {
        return;
    }
    let shorter = CORRECTION.strip_suffix('.').unwrap();
    for (repeat, event, is_behind_the_claim, lifetime, written) in [
        (shorter, "mark_stale", false, "lasting", 1),
        (CORRECTION, "mark_stale", false, "lasting", 0),
        (shorter, "mark_disputed", false, "lasting", 1),
        (CORRECTION, "mark_disputed", false, "lasting", 0),
        (shorter, "mark_stale", true, "lasting", 1),
        (CORRECTION, "mark_stale", true, "lasting", 0),
        (shorter, "mark_stale", false, "current_work", 1),
    ] {
        let case = format!("{repeat} {event} {is_behind_the_claim} {lifetime}");
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("repeat", "user", repeat)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        offer_on(&daemon, opencode, ("observed", "assistant", REPORT)).await;
        let contests = |offered: &Value| json!({"contests": [offered[0]["id"]]});
        extract_on(&daemon, opencode, contests).await;
        let (contested, _) = record_of(&daemon, CORRECTION).await;
        if !is_behind_the_claim {
            mark(&daemon, event, &contested).await;
        }
        let work = next(&daemon).await;
        if is_behind_the_claim {
            mark(&daemon, event, &contested).await;
        }
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let rows = prompt["existing_memories"].as_array().unwrap();
        let named = rows.iter().find(|row| row["contested"] == true);
        let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
        let memory = &mut answer["decisions"][0]["memories"][0];
        memory["lifetime"] = json!(lifetime);
        memory["duplicate_of"] = named.expect("the contested correction is offered")["id"].clone();
        let submit = json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": answer.to_string()});
        let settled = daemon.call(submit).await;
        assert_eq!(settled["state"], "processed", "{case}: {settled}");
        // The rows of the repeat's own message, in each domain.
        let of_repeat = |read: Value| {
            let rows = read["rows"].as_array().unwrap().clone();
            let record = |row: &Value| {
                let record = row["decision"]["payload"]["rationale"].as_str();
                serde_json::from_str::<Value>(record.unwrap_or_default()).unwrap_or_default()
            };
            rows.into_iter()
                .map(|row| (record(&row), row))
                .filter(|(record, _)| record["message"] == "repeat")
                .collect::<Vec<_>>()
        };
        let found = of_repeat(daemon.read("explicit_search", None, None).await);
        assert_eq!(found.len(), written, "{case}: {found:?}");
        for (record, row) in found {
            assert_eq!(row["object"]["domain_id"], "memory", "{case}: {row}");
            assert_eq!(row["labeled"], true, "{case}: {row}");
            assert_eq!(
                (&record["lifetime"], &record["restates"]),
                (&json!("request"), &contested),
                "{case}: {row}"
            );
        }
        let delivered = of_repeat(daemon.read("auto_inject", None, None).await);
        assert_eq!(delivered.len(), 0, "{case}: {delivered:?}");
        assert_eq!(stored_of(&daemon, "contested_by").await, 1, "{case}");
        daemon.shutdown().await;
    }
}

/// The late statement repeats one that the user rejected, here with the second line of a failure behind it. The usual
/// checks at the commit read its own words alone: it is stored rejected, so no search finds it, and the correction
/// stands. A text that takes the failure's line repeats nothing rejected and is found.
#[tokio::test]
async fn a_late_repeat_of_a_rejected_statement_is_found_by_no_search() {
    if ran_in_a_child("a_late_repeat_of_a_rejected_statement_is_found_by_no_search") {
        return;
    }
    const LATE: &str = "Error: use port 4321 for the staging server.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-0", "user", LATE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    let (rejected, _) = record_of(&daemon, LATE).await;
    mark(&daemon, "explicit_reject", &rejected).await;
    let typed = format!("{LATE}\nat startup the address was already in use");
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", &typed)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let prompt = extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"content": LATE, "quote": LATE, "replaces": offered[0]["id"]}),
    )
    .await;
    assert!(offered(&prompt)[0].0.contains(CORRECTION), "{prompt}");
    assert_eq!(stored_of(&daemon, "port 4321").await, 0);
    let rejected: i64 = rusqlite::Connection::open(daemon.store().db_path_for_test())
        .unwrap()
        .query_row(
            "SELECT COUNT(DISTINCT subject_object_id) FROM admission_decisions
              WHERE disposition='rejected' AND subject_object_id LIKE 'mem_%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        rejected, 2,
        "the late repeat is stored, rejected as the first one is"
    );
    let (_, record) = record_of(&daemon, CORRECTION).await;
    assert_eq!(record.get("contested_by"), None, "{record}");
    assert_eq!(delivered_of(&daemon, CORRECTION).await, 1);
    assert_drained(&daemon, 3).await;
    daemon.shutdown().await;
}

/// The id of the offered memory whose text holds `text`.
fn offered_id(offered: &Value, text: &str) -> Value {
    let rows = offered.as_array().unwrap();
    let row = rows
        .iter()
        .find(|row| row["content"].as_str().unwrap().contains(text));
    row.unwrap_or_else(|| panic!("{text} is offered: {offered}"))["id"].clone()
}

/// The answer gives the late words twice, once as the user closed them and once without the closing mark, and names the
/// correction for one of the two alone. They are the same words: both are kept for search, in one row, and the block
/// shows neither. A rule that compares the two quotations letter for letter delivers the one that names no rule.
#[tokio::test]
async fn the_late_words_are_the_same_words_without_their_closing_mark() {
    if ran_in_a_child("the_late_words_are_the_same_words_without_their_closing_mark") {
        return;
    }
    const UNCLOSED: &str = "Use port 4321 for the staging server";
    for (late, other) in [(UNCLOSED, FIRST), (FIRST, UNCLOSED)] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        let links = |offered: &Value| {
            json!([
                {"content": "entry 0", "quote": late, "replaces": offered[0]["id"]},
                {"content": "entry 1", "quote": other},
            ])
        };
        extract_on(&daemon, PI_SESSION, links).await;
        let block = next_block(&daemon).await;
        assert!(block.contains(CORRECTION), "{late}: {block}");
        assert!(!block.contains("port 4321"), "{late}: {block}");
        assert_eq!(
            (
                stored_of(&daemon, UNCLOSED).await,
                delivered_of(&daemon, UNCLOSED).await,
                stored_of(&daemon, "typed_before").await,
                delivered_of(&daemon, CORRECTION).await
            ),
            (1, 0, 1, 1),
            "{late}"
        );
        daemon.shutdown().await;
    }
}

/// The answer for the late statement names the correction as contested and, as the copy of its words, an assistant's
/// report that shares no content word with them. A copy named beside a contest is released where the two share no
/// content word, and the contest of a later statement is dropped behind that check. So the statement is stored as a
/// fact of its own that restates nothing, and no contest is recorded. A rule that drops the contest ahead of the check
/// keeps the copy, and the statement's record then names the report as restated.
#[tokio::test]
async fn a_late_statement_keeps_no_copy_that_its_answer_names_beside_a_contest() {
    if ran_in_a_child("a_late_statement_keeps_no_copy_that_its_answer_names_beside_a_contest") {
        return;
    }
    const LINTER_REPORT: &str = "The linter ran before the last commit.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(
        &daemon,
        PI_SESSION,
        ("reported", "assistant", LINTER_REPORT),
    )
    .await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    let typed = format!("{FIRST} {OTHER}");
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", &typed)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    let links = |offered: &Value| {
        json!({"content": FIRST, "quote": FIRST, "duplicate_of": offered_id(offered, LINTER_REPORT),
            "contests": [offered_id(offered, CORRECTION)]})
    };
    extract_on(&daemon, PI_SESSION, links).await;
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(record.get("restates"), None, "{record}");
    assert_eq!(
        (
            delivered_of(&daemon, FIRST).await,
            stored_of(&daemon, LINTER_REPORT).await,
            delivered_of(&daemon, CORRECTION).await,
            stored_of(&daemon, "contested_by").await
        ),
        (1, 1, 1, 0)
    );
    daemon.shutdown().await;
}

/// The rows of the domain `memory` on `surface` whose record names the message `message`.
async fn rows_from(daemon: &KernelDaemon, surface: &str, message: &str) -> Vec<(Value, Value)> {
    let read = daemon.read(surface, None, None).await;
    let rows = read["rows"].as_array().unwrap().clone();
    let record = |row: &Value| {
        let record = row["decision"]["payload"]["rationale"].as_str();
        serde_json::from_str::<Value>(record.unwrap_or_default()).unwrap_or_default()
    };
    rows.into_iter()
        .filter(|row| row["object"]["domain_id"] == "memory")
        .map(|row| (record(&row), row))
        .filter(|(record, _)| record["message"] == message)
        .collect()
}

/// The door is closed for a contested statement alone. Here the correction is kept for search alone, as a request of
/// its own turn, and nothing contests it. The Kernel serves it as no approved statement, so a lasting repeat that the
/// user typed before it is recorded as a fact of its own, approved, and names it as restated, as the duplicate rule has
/// it for every such repeat. A rule that classes each earlier repeat of a later statement a request writes nothing.
#[tokio::test]
async fn an_earlier_repeat_of_an_uncontested_statement_follows_the_duplicate_rule_as_typed() {
    if ran_in_a_child(
        "an_earlier_repeat_of_an_uncontested_statement_follows_the_duplicate_rule_as_typed",
    ) {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("repeat", "user", CORRECTION)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, |_| json!({"lifetime": "request"})).await;
    let (later, _) = record_of(&daemon, CORRECTION).await;
    assert_eq!(delivered_of(&daemon, CORRECTION).await, 0);
    let copy = |offered: &Value| json!({"duplicate_of": offered[0]["id"]});
    let prompt = extract_on(&daemon, PI_SESSION, copy).await;
    assert_eq!(
        offered(&prompt),
        [(&*format!("User stated: {CORRECTION}"), true)],
        "{prompt}"
    );
    let delivered = rows_from(&daemon, "auto_inject", "repeat").await;
    let [(record, row)] = delivered.as_slice() else {
        panic!("the repeat is delivered as a fact of its own: {delivered:?}");
    };
    assert_eq!(row["labeled"], false, "{row}");
    assert_eq!(record["restates"], later, "{row}");
    assert_eq!(stored_of(&daemon, CORRECTION).await, 2);
    daemon.shutdown().await;
}

/// The contested correction is marked stale, and a statement of other words that the user typed before it names it as
/// its copy. A statement of another text is written beside a later statement as beside any other: the Kernel serves no
/// approved fact of the stale words, so this one is recorded as a fact of its own, approved, and names the stale one as
/// restated, and the contest stays. A rule that classes it a request, as the word-for-word repeat is classed, keeps it
/// out of the block.
#[tokio::test]
async fn an_earlier_statement_of_other_words_is_written_beside_a_stale_contested_one() {
    if ran_in_a_child("an_earlier_statement_of_other_words_is_written_beside_a_stale_contested_one")
    {
        return;
    }
    const OTHER_WORDS: &str = "The staging server takes port 5000 from now on.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("earlier", "user", OTHER_WORDS)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, opencode, ("observed", "assistant", REPORT)).await;
    let contests = |offered: &Value| json!({"contests": [offered[0]["id"]]});
    extract_on(&daemon, opencode, contests).await;
    let (contested, _) = record_of(&daemon, CORRECTION).await;
    mark(&daemon, "mark_stale", &contested).await;
    let copy = |offered: &Value| {
        let rows = offered.as_array().unwrap();
        let named = rows.iter().find(|row| row["contested"] == true);
        json!({"duplicate_of": named.expect("the contested correction is offered")["id"]})
    };
    extract_on(&daemon, PI_SESSION, copy).await;
    let delivered = rows_from(&daemon, "auto_inject", "earlier").await;
    let [(record, row)] = delivered.as_slice() else {
        panic!("the earlier statement is delivered as a fact of its own: {delivered:?}");
    };
    assert_eq!(row["labeled"], false, "{row}");
    assert_eq!(record["restates"], contested, "{row}");
    assert_eq!(stored_of(&daemon, "contested_by").await, 1);
    daemon.shutdown().await;
}

/// One batch holds the repeat of the contested correction and an unrelated message, one typed ahead of the correction
/// and one behind it. Each message is judged by its own place: the repeat typed behind the correction settles its
/// contest, and the one typed ahead leaves it. A rule that judges a batch by its first message leaves the contest in
/// the first case, and one that judges it by its last settles it in the second.
#[tokio::test]
async fn a_repeat_in_a_batch_is_judged_by_its_own_place() {
    if ran_in_a_child("a_repeat_in_a_batch_is_judged_by_its_own_place") {
        return;
    }
    let contests = |offered: &Value| json!({"contests": [offered[0]["id"]]});
    for (ahead, behind, contested) in [(OTHER, CORRECTION, 0), (CORRECTION, OTHER, 1)] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", ahead)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        offer_on(&daemon, opencode, ("observed", "assistant", REPORT)).await;
        extract_on(&daemon, opencode, contests).await;
        assert_eq!(stored_of(&daemon, "contested_by").await, 1);
        offer_on(&daemon, PI_SESSION, ("typed-3", "user", behind)).await;
        let prompt = answer_on(&daemon, PI_SESSION, |work, prompt| {
            let rows = prompt["existing_memories"].as_array().unwrap();
            let named = rows.iter().find(|row| row["contested"] == true);
            let messages = prompt["messages"].as_array().unwrap();
            let repeat = messages.iter().position(|sent| sent["text"] == CORRECTION);
            let mut answer: Value = serde_json::from_str(&whole_answer(work)).unwrap();
            answer["decisions"][repeat.expect("the repeat is in the batch")]["memories"][0]
                ["duplicate_of"] = named.expect("the contested correction is offered")["id"].clone();
            answer
        })
        .await;
        assert_eq!(
            [
                &prompt["messages"][0]["text"],
                &prompt["messages"][1]["text"]
            ],
            [ahead, behind],
            "one batch holds the two: {prompt}"
        );
        assert_eq!(
            (
                stored_of(&daemon, CORRECTION).await,
                delivered_of(&daemon, OTHER).await,
                stored_of(&daemon, "contested_by").await
            ),
            (1, 1, contested),
            "typed ahead of the correction: {ahead}"
        );
        daemon.shutdown().await;
    }
}

/// The answer for the late statement gives it a class of its own beside the correction that it names as replaced: work
/// in progress, a request, a status, or a rule not yet settled. Whatever the class, the statement is kept for search as
/// a request and the correction stands alone in the block. A rule that holds for a lasting statement alone delivers the
/// late words as work in progress, and records no rule for the others.
#[tokio::test]
async fn a_late_statement_is_kept_for_search_whatever_class_its_answer_gives() {
    if ran_in_a_child("a_late_statement_is_kept_for_search_whatever_class_its_answer_gives") {
        return;
    }
    for lifetime in ["current_work", "request", "status", "unsettled"] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        let classed = |offered: &Value| json!({"replaces": offered[0]["id"], "lifetime": lifetime});
        extract_on(&daemon, PI_SESSION, classed).await;
        assert_eq!(stored_of(&daemon, FIRST).await, 1, "{lifetime}");
        assert_the_correction_stands(&daemon).await;
        daemon.shutdown().await;
    }
}

/// A road with no failed call and no closed session. The first statement corrects an older rule, and while the model
/// answers for it the user corrects that rule in OpenCode: the first statement's plan meets a conflict at its commit
/// and takes nothing. A third statement, typed in OpenCode behind both, replaces the correction. Pi then reads the
/// first statement again, and its answer names the third as replaced. Its row stands ahead of the third's, so it
/// replaces nothing: it is kept for search as typed before the third, which stands alone in the block.
#[tokio::test]
async fn a_statement_read_again_behind_a_conflict_replaces_no_rule_typed_behind_it() {
    if ran_in_a_child("a_statement_read_again_behind_a_conflict_replaces_no_rule_typed_behind_it") {
        return;
    }
    const OLDER: &str = "Use port 1234 for the staging server.";
    const THIRD: &str = "Use port 6000 for the staging server, not 5000.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-0", "user", OLDER)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, replaces).await;
    assert_eq!(
        (
            stored_of(&daemon, OLDER).await,
            delivered_of(&daemon, CORRECTION).await
        ),
        (0, 1),
        "the correction replaced the older rule while the model answered"
    );
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
    answer["decisions"][0]["memories"][0]["replaces"] =
        offered_id(&prompt["existing_memories"], OLDER);
    daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(
        stored_of(&daemon, FIRST).await,
        0,
        "the plan met a conflict at its commit and took nothing"
    );
    offer_on(&daemon, opencode, ("typed-3", "user", THIRD)).await;
    extract_on(
        &daemon,
        opencode,
        |offered| json!({"replaces": offered_id(offered, CORRECTION)}),
    )
    .await;
    kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    let prompt = extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"replaces": offered_id(offered, THIRD)}),
    )
    .await;
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    let (third, _) = record_of(&daemon, THIRD).await;
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(
        (&record["typed_before"], &record["lifetime"]),
        (&third, &json!("request")),
        "{record}"
    );
    assert_eq!(
        (
            delivered_of(&daemon, FIRST).await,
            delivered_of(&daemon, THIRD).await,
            stored_of(&daemon, CORRECTION).await,
            stored_of(&daemon, OLDER).await
        ),
        (0, 1, 0, 0)
    );
    let block = next_block(&daemon).await;
    assert!(block.contains(THIRD), "{block}");
    assert!(!block.contains("port 4321"), "{block}");
    daemon.shutdown().await;
}

/// The rule that the tests below state twice.
const RULE: &str = "Use port 5000 for the staging server.";
/// The rule as a person pastes it under a prompt.
const PASTED: &str = "Tidy the notes.\n\nUse port 5000 for the staging server.";
/// A report that contests the rule.
const SEEN: &str = "The staging server listens on port 6000.";
/// What an answer says of the memories that its request offers ([`extract_on`]).
type Answer<'a> = &'a dyn Fn(&Value) -> Value;

/// The answer that names the offered rule as the copy of the words [`RULE`].
fn copy(offered: &Value) -> Value {
    json!({"content": RULE, "quote": RULE, "duplicate_of": offered_id(offered, RULE)})
}

/// The answer that holds no memory, as the request asks for a repeat of an uncontested rule.
fn none(_: &Value) -> Value {
    json!([])
}

/// The user types an unrelated sentence in OpenCode, a rule in Pi, and another port in OpenCode, where both messages
/// wait, and then the rule again in Pi. The repeat
/// writes no fact beside the rule that stands, and the rule's record names the repeat's message as the one that stated
/// it again, with the commit that first recorded the rule. A second repeat behind the same waiting message leaves that
/// record. OpenCode's statement is then read, and its answer names the rule as replaced. The user's last word is the
/// repeat, typed behind it, so it replaces nothing: it is kept for search as typed before the rule, which stands in the
/// block.
///
/// The repeat's answer names the rule as its copy; or holds no memory, where the daemon finds the rule's words in the
/// message, here pasted under another paragraph, in one case typed without their closing mark, and in one typed so
/// above a quoted line that holds the mark, where the words as they are stored are no statement of the message. In
/// the fifth case a
/// report contests the rule first, and the repeat
/// settles that contest. In the last the repeat is read behind two answers that could not be. A record that names the
/// rule's first message alone lets the late statement replace the rule
/// in each case, and so does a daemon that judges the repeat by the first message that waits, which was typed ahead
/// of the rule. A daemon that records every repeat while a message waits names the second one.
#[tokio::test]
async fn a_statement_read_late_replaces_no_rule_that_a_later_message_states_again() {
    if ran_in_a_child("a_statement_read_late_replaces_no_rule_that_a_later_message_states_again") {
        return;
    }
    let answers: [(&str, Answer, &str, bool, usize); 6] = [
        ("names the rule as its copy", &copy, RULE, false, 0),
        ("holds no memory", &none, PASTED, false, 0),
        (
            "holds no memory, and the words stand without their closing mark",
            &none,
            "Use port 5000 for the staging server",
            false,
            0,
        ),
        (
            "holds no memory, and the words stand as a paragraph above a quotation that holds their mark",
            &none,
            "Use port 5000 for the staging server\n\n> Use port 5000 for the staging server.",
            false,
            0,
        ),
        ("names the contested rule as its copy", &copy, RULE, true, 0),
        (
            "holds no memory behind two unread ones",
            &none,
            PASTED,
            false,
            2,
        ),
    ];
    for (case, answer, typed, contested, unread) in answers {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, opencode, ("typed-0", "user", OTHER)).await;
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
        extract_on(&daemon, PI_SESSION, no_links).await;
        let (row, _) = record_of(&daemon, RULE).await;
        let first = memories_of(&daemon, "explicit_search", RULE).await;
        let first = &first[0]["object"]["created_commit_seq"];
        offer_on(&daemon, opencode, ("typed-2", "user", FIRST)).await;
        if contested {
            offer_on(&daemon, PI_SESSION, ("observed", "assistant", SEEN)).await;
            extract_on(
                &daemon,
                PI_SESSION,
                |offered| json!({"contests": [offered_id(offered, RULE)]}),
            )
            .await;
            assert_eq!(stored_of(&daemon, "contested_by").await, 1);
        }
        offer_on(&daemon, PI_SESSION, ("typed-3", "user", typed)).await;
        leave_unread(&daemon, unread).await;
        extract_on(&daemon, PI_SESSION, answer).await;
        assert_eq!(
            (
                delivered_of(&daemon, RULE).await,
                stored_of(&daemon, "contested_by").await
            ),
            (1, 0),
            "the repeat writes no fact beside the rule and leaves no contest; its answer {case}"
        );
        let (rule, stated) = record_of(&daemon, RULE).await;
        // A repeat settles a contest in a new row, which keeps the commit that first recorded the rule. It writes no
        // row where nothing contests the rule.
        let kept = contested.then_some(first);
        assert_eq!(
            (rule != row, stated.get("stated_seq")),
            (contested, kept),
            "{case}: {stated}"
        );
        assert_eq!(
            stated["stated_again"],
            json!({"session": SESSION, "message": "typed-3"}),
            "the repeat's message is recorded beside the rule; the repeat's \
             answer {case}: {stated}"
        );
        offer_on(&daemon, PI_SESSION, ("typed-4", "user", typed)).await;
        extract_on(&daemon, PI_SESSION, answer).await;
        assert_eq!(
            record_of(&daemon, RULE).await,
            (rule.clone(), stated),
            "a second repeat behind the same waiting message leaves the row; its answer {case}"
        );
        let prompt = extract_on(
            &daemon,
            opencode,
            |offered| json!({"replaces": offered_id(offered, RULE)}),
        )
        .await;
        let read = prompt["messages"].as_array().unwrap();
        assert!(
            read.iter().any(|message| message["text"] == FIRST),
            "{prompt}"
        );
        let (_, record) = record_of(&daemon, FIRST).await;
        assert_eq!(
            (&record["typed_before"], &record["lifetime"]),
            (&rule, &json!("request")),
            "the late statement is kept for search as typed before the rule that stands; the repeat's answer \
             {case}: {record}"
        );
        assert_eq!(
            (
                delivered_of(&daemon, RULE).await,
                delivered_of(&daemon, FIRST).await
            ),
            (1, 0),
            "{case}"
        );
        let block = next_block(&daemon).await;
        assert!(
            block.contains(RULE) && !block.contains("port 4321"),
            "{case}: {block}"
        );
        offer_on(&daemon, opencode, ("typed-5", "user", OTHER)).await;
        offer_on(&daemon, PI_SESSION, ("typed-6", "user", typed)).await;
        extract_on(&daemon, PI_SESSION, answer).await;
        let (again, stated) = record_of(&daemon, RULE).await;
        assert_eq!(
            (
                again,
                &stated["stated_again"]["message"],
                stated.get("stated_seq")
            ),
            (rule, &json!("typed-6"), kept),
            "a repeat behind a further waiting message is recorded in the first one's place; its answer {case}"
        );
        daemon.shutdown().await;
    }
}

/// A repeat that is read late, behind a later statement of the same rule, is not the rule's newest statement. The rule
/// stands, stored from a message in OpenCode. The user then types an unrelated sentence in OpenCode, which waits there, the
/// rule again in Pi, where the call reaches no provider, another port in OpenCode, and the rule once more in Pi, which
/// is read at once and recorded as the rule's newest statement. Pi's waiting repeat is read next and leaves that
/// record, whatever its answer says of it. OpenCode's statement of the other port was typed ahead of the recorded
/// repeat, so it replaces nothing. A daemon that judges the late repeat by the rule's first message, or that records
/// each repeat as the newest, names the waiting repeat, and the statement typed behind it replaces the rule.
#[tokio::test]
async fn a_repeat_read_late_leaves_the_rule_the_message_that_stated_it_last() {
    if ran_in_a_child("a_repeat_read_late_leaves_the_rule_the_message_that_stated_it_last") {
        return;
    }
    let plain = |_: &Value| json!({"content": RULE, "quote": RULE});
    let answers: [(&str, Answer); 3] = [
        ("names the rule as its copy", &copy),
        ("gives the statement with no link", &plain),
        ("holds no memory", &none),
    ];
    for (case, answer) in answers {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, opencode, ("typed-a", "user", RULE)).await;
        extract_on(&daemon, opencode, no_links).await;
        offer_on(&daemon, opencode, ("typed-0", "user", OTHER)).await;
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", PASTED)).await;
        fail_the_next_call(&daemon).await;
        kernel::test_clock::step(-MINUTE_MS);
        offer_on(&daemon, opencode, ("typed-2", "user", FIRST)).await;
        offer_on(&daemon, PI_SESSION, ("typed-3", "user", RULE)).await;
        let prompt = extract_on(&daemon, PI_SESSION, copy).await;
        assert_eq!(
            prompt["messages"].as_array().map(Vec::len),
            Some(1),
            "{prompt}"
        );
        let row = record_of(&daemon, RULE).await;
        assert_eq!(row.1["stated_again"]["message"], "typed-3", "{row:?}");
        kernel::test_clock::step(MINUTE_MS + PAST_THE_BACKOFF_MS);
        let prompt = extract_on(&daemon, PI_SESSION, answer).await;
        assert_eq!(prompt["messages"][0]["text"], PASTED, "{prompt}");
        assert_eq!(
            record_of(&daemon, RULE).await,
            row,
            "the rule's record keeps the message typed last; the late repeat's answer {case}"
        );
        extract_on(
            &daemon,
            opencode,
            |offered| json!({"replaces": offered_id(offered, RULE)}),
        )
        .await;
        let (_, record) = record_of(&daemon, FIRST).await;
        assert_eq!(
            (
                &record["typed_before"],
                delivered_of(&daemon, RULE).await,
                delivered_of(&daemon, FIRST).await
            ),
            (&row.0, 1, 0),
            "the late repeat's answer {case}: {record}"
        );
        daemon.shutdown().await;
    }
}

/// A message that holds a stored statement's words, and whose answer holds no memory, states no standing rule again in
/// six cases, and the statement's one row stays as it is, also while a message of the other harness waits between the
/// statement and that message, where a repeat would be recorded. A
/// contested rule keeps its contest, which only a repeat that the answer names settles. A statement kept for search
/// alone gets no second row. Words on a quoted line are not the user's statement. The message that the rule was stored
/// from, edited behind the rule's sentence, is no later message. Work in progress is stated again only by a message
/// that holds its words alone. The rule's words under a question mark are a question. A daemon that takes each message
/// that holds the words for a later repeat settles the contest, writes a second row, or writes the row anew.
#[tokio::test]
async fn a_message_that_states_no_standing_rule_again_leaves_its_row() {
    if ran_in_a_child("a_message_that_states_no_standing_rule_again_leaves_its_row") {
        return;
    }
    let quoted = format!("> {RULE}\n\nWho wrote this?");
    let edited = format!("{RULE} Thanks.");
    for (case, class, contested, (id, typed)) in [
        ("the rule is contested", json!({}), true, ("typed-2", RULE)),
        (
            "the statement is kept for search alone",
            json!({"lifetime": "request"}),
            false,
            ("typed-2", RULE),
        ),
        (
            "the words stand on a quoted line",
            json!({}),
            false,
            ("typed-2", &quoted),
        ),
        (
            "the rule's own message is edited",
            json!({}),
            false,
            ("typed-1", &edited),
        ),
        (
            "the statement is work in progress beside other words",
            json!({"lifetime": "current_work"}),
            false,
            ("typed-2", PASTED),
        ),
        (
            "the words are asked as a question",
            json!({}),
            false,
            ("typed-2", "Use port 5000 for the staging server?"),
        ),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
        extract_on(&daemon, PI_SESSION, |_| class.clone()).await;
        if contested {
            offer_on(&daemon, PI_SESSION, ("observed", "assistant", SEEN)).await;
            extract_on(
                &daemon,
                PI_SESSION,
                |offered| json!({"contests": [offered_id(offered, RULE)]}),
            )
            .await;
        }
        let row = record_of(&daemon, RULE).await;
        let delivered = delivered_of(&daemon, RULE).await;
        assert_eq!(
            (
                row.1.get("contested_by").is_some(),
                row.1.get("stated_again"),
                delivered
            ),
            (
                contested,
                None,
                usize::from(class != json!({"lifetime": "request"}))
            ),
            "{case}: {row:?}"
        );
        offer_on(&daemon, opencode, ("waits", "user", OTHER)).await;
        offer_on(&daemon, PI_SESSION, (id, "user", typed)).await;
        extract_on(&daemon, PI_SESSION, none).await;
        assert_eq!(record_of(&daemon, RULE).await, row, "{case}");
        assert_eq!(delivered_of(&daemon, RULE).await, delivered, "{case}");
        daemon.shutdown().await;
    }
}

/// A message holds the words of a stored rule and then corrects it, and its answer names the rule as replaced. The rule
/// is named once, as the one replaced: the correction stands and the rule is gone. A daemon that also takes the
/// message for a repeat of the rule names the rule a second time, and the plan cannot commit.
#[tokio::test]
async fn a_message_that_corrects_the_rule_it_holds_replaces_it() {
    if ran_in_a_child("a_message_that_corrects_the_rule_it_holds_replaces_it") {
        return;
    }
    const CHANGE: &str = "Use port 6000 for the staging server from now on.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, opencode, ("typed-0", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    let both = format!("{RULE} {CHANGE}");
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", &both)).await;
    extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"content": CHANGE, "quote": CHANGE, "replaces": offered_id(offered, RULE)}),
    )
    .await;
    assert_eq!(
        (
            delivered_of(&daemon, CHANGE).await,
            delivered_of(&daemon, "port 5000").await
        ),
        (1, 0)
    );
    assert_drained(&daemon, 2).await;
    daemon.shutdown().await;
}

/// The user pastes one rule under each of sixteen prompts in one harness, and each message is read before the next is
/// typed. No message waits ahead of a repeat, so none can be read late behind it, and the rule's row stays as it was
/// stored, under its id, whatever the answer says of the repeat: that it is the rule's copy, the statement with no
/// link, or nothing. A daemon that writes the row anew for each repeat changes the rule's id sixteen times and reaches
/// the bound on the rows that replace a statement.
#[tokio::test]
async fn a_rule_pasted_under_each_prompt_keeps_its_row() {
    if ran_in_a_child("a_rule_pasted_under_each_prompt_keeps_its_row") {
        return;
    }
    let plain = |_: &Value| json!({"content": RULE, "quote": RULE});
    let answers: [Answer; 3] = [&copy, &plain, &none];
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("typed-0", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    let row = record_of(&daemon, RULE).await;
    for pasted in 1..=16 {
        let typed = format!("Tidy the notes of week {pasted}.\n\n{RULE}");
        let id = format!("typed-{pasted}");
        offer_on(&daemon, PI_SESSION, (&id, "user", &typed)).await;
        extract_on(&daemon, PI_SESSION, answers[pasted % 3]).await;
        assert_eq!(record_of(&daemon, RULE).await, row, "the repeat {pasted}");
    }
    // Two more are read as one batch: the message that waits behind the first is none that can be read late.
    for pasted in 17..=18 {
        let typed = format!("Tidy the notes of week {pasted}.\n\n{RULE}");
        let id = format!("typed-{pasted}");
        offer_on(&daemon, PI_SESSION, (&id, "user", &typed)).await;
    }
    extract_on(&daemon, PI_SESSION, none).await;
    assert_eq!(record_of(&daemon, RULE).await, row, "a batch of two");
    assert_drained(&daemon, 19).await;
    daemon.shutdown().await;
}

/// Two messages that paste the rule are typed in Pi and read as one batch whose answers hold no memory. A message of
/// OpenCode waits ahead of the first, and OpenCode's statement of another port waits between the two. The first repeat
/// is recorded beside the rule, whose row stays, so the second commits behind it in the same pass: it is recorded as the
/// rule's newest statement, since the other port was typed behind the first repeat. That statement then replaces
/// nothing. A daemon that judges the second repeat by the rule's first message alone leaves the rule with the first
/// repeat, and the statement typed behind it replaces the rule.
#[tokio::test]
async fn two_repeats_of_a_batch_are_recorded_in_their_order() {
    if ran_in_a_child("two_repeats_of_a_batch_are_recorded_in_their_order") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-a", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    let (row, _) = record_of(&daemon, RULE).await;
    offer_on(&daemon, opencode, ("typed-0", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", PASTED)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", FIRST)).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", RULE)).await;
    let prompt = extract_on(&daemon, PI_SESSION, none).await;
    assert_eq!(
        prompt["messages"].as_array().map(Vec::len),
        Some(2),
        "{prompt}"
    );
    let (rule, stated) = record_of(&daemon, RULE).await;
    assert_eq!(stated["stated_again"]["message"], "typed-3", "{stated}");
    let raw = rusqlite::Connection::open(daemon.store().db_path_for_test()).unwrap();
    let repeats = "SELECT json_extract(json_extract(event_payload,'$.summary'),'$.message') FROM decision_events
                   WHERE event_kind='stated_again' ORDER BY event_ordinal";
    let mut repeats = raw.prepare(repeats).unwrap();
    let repeats: Vec<String> = (repeats.query_map([], |row| row.get(0)).unwrap())
        .map(Result::unwrap)
        .collect();
    assert_eq!(repeats, ["typed-1", "typed-3"]);
    assert_eq!(rule, row, "the rule keeps its row");
    extract_on(
        &daemon,
        opencode,
        |offered| json!({"replaces": offered_id(offered, RULE)}),
    )
    .await;
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(
        (
            &record["typed_before"],
            delivered_of(&daemon, RULE).await,
            delivered_of(&daemon, FIRST).await
        ),
        (&rule, 1, 0),
        "{record}"
    );
    daemon.shutdown().await;
}

/// A message that waits in the queue of an observational route can be read late as one of a harness can. The rule
/// stands, the user states another port on such a route, where it waits, and the rule again in Pi: the repeat is
/// recorded. A daemon that looks for waiting messages in the queues of the two harnesses alone records nothing.
#[tokio::test]
async fn a_message_that_waits_on_an_observed_route_counts_as_waiting() {
    if ran_in_a_child("a_message_that_waits_on_an_observed_route_counts_as_waiting") {
        return;
    }
    const OBSERVED: &str = "observed-session";
    let daemon = start().await;
    let route = RouteHandle {
        channel: 13,
        epoch: 1,
    };
    let identity = route_identity(daemon.project(), daemon::OBSERVATIONAL_HARNESS, OBSERVED);
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, (route, OBSERVED), ("typed-2", "user", FIRST)).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, copy).await;
    let (_, stated) = record_of(&daemon, RULE).await;
    assert_eq!(stated["stated_again"]["message"], "typed-3", "{stated}");
    daemon.shutdown().await;
}

/// Words that a reading of the message gives to another speaker are no repeat of the user's. The rule stands, a
/// message of OpenCode waits, and the user sends a message in Pi that holds the rule's words under another paragraph.
/// Its answer holds no memory. Where the statement reading names nothing in the message, or gives the paragraph above
/// the rule to another speaker, the daemon adds the repeat
/// and it is recorded. Where the reading gives the rule's words to another speaker, the daemon adds none: the rule's
/// row stays as it is. So it is where the message holds the rule's words twice and the reading gives a longer
/// quotation over one of the two places to another speaker. A daemon that adds the repeat without a look at what was
/// read records it in each case, and
/// one that adds none where a reading is on, or where it gave any words of the message to another, records too few.
#[tokio::test]
async fn words_that_a_reading_gives_to_another_speaker_are_no_repeat_of_the_users() {
    let readings = json!({"statement_reading": {"enabled": true}});
    if ran_in_a_child_with(
        "words_that_a_reading_gives_to_another_speaker_are_no_repeat_of_the_users",
        readings,
    ) {
        return;
    }
    let nothing = json!({"statements": []});
    let other = |quote: &str| {
        json!({"statements": [
            {"quote": quote, "holds": "lasting", "speaker": "other", "category": "PROJECT_RULES"}]})
    };
    let (others, beside) = (other(RULE), other("Tidy the notes."));
    let quoted = format!("The README says: {RULE}");
    let (twice, longer) = (format!("{RULE}\n\n{quoted}"), other(&quoted));
    let recorded = json!("typed-3");
    for (typed, read, recorded) in [
        (PASTED, &nothing, recorded.clone()),
        (PASTED, &others, Value::Null),
        (PASTED, &beside, recorded.clone()),
        (twice.as_str(), &nothing, recorded),
        (twice.as_str(), &longer, Value::Null),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
        answer_on(&daemon, PI_SESSION, |_, _| nothing.clone()).await;
        extract_on(&daemon, PI_SESSION, no_links).await;
        let (rule, _) = record_of(&daemon, RULE).await;
        offer_on(&daemon, opencode, ("typed-2", "user", FIRST)).await;
        offer_on(&daemon, PI_SESSION, ("typed-3", "user", typed)).await;
        answer_on(&daemon, PI_SESSION, |_, _| read.clone()).await;
        extract_on(&daemon, PI_SESSION, none).await;
        let (row, stated) = record_of(&daemon, RULE).await;
        assert_eq!(
            (&stated["stated_again"]["message"], row),
            (&recorded, rule),
            "the message {typed}, and the reading answered {read}: {stated}"
        );
        daemon.shutdown().await;
    }
}

/// A message of OpenCode is read late: its extraction was given the rule as it stood, and while the model answers the
/// user states the rule again in Pi. The repeat leaves the rule's row, and the answer, which replaces the rule or
/// contests it by that row, meets a conflict and takes nothing. The message is then read again against the rule as it was
/// stated last, which is a later statement for it: the rule stands with no contest, and a replacement is kept for
/// explicit search alone. A daemon that asks only whether the row still stands lets the older message take the rule that
/// the user stated a moment ago.
#[tokio::test]
async fn an_answer_drawn_up_ahead_of_a_repeat_takes_nothing_from_the_rule() {
    if ran_in_a_child("an_answer_drawn_up_ahead_of_a_repeat_takes_nothing_from_the_rule") {
        return;
    }
    for link in ["replaces", "contests"] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        let links = |offered: &Value| {
            let rule = offered_id(offered, RULE);
            json!({link: if link == "replaces" { rule } else { json!([rule]) }})
        };
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
        extract_on(&daemon, PI_SESSION, no_links).await;
        let (row, _) = record_of(&daemon, RULE).await;
        offer_on(&daemon, opencode, ("typed-2", "user", FIRST)).await;
        let asked = json!({"method": "memory.capture.next", "session_id": SECOND, "model": MODEL});
        let work = daemon.call_on(opencode.0, asked).await;
        offer_on(&daemon, PI_SESSION, ("typed-3", "user", RULE)).await;
        extract_on(&daemon, PI_SESSION, copy).await;
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
        let named = links(&prompt["existing_memories"]);
        answer["decisions"][0]["memories"][0][link] = named[link].clone();
        let submit = json!({"method": "memory.capture.submit", "session_id": SECOND,
            "lease": work["lease"], "model": work["model"], "output": answer.to_string()});
        let settled = daemon.call_on(opencode.0, submit).await;
        assert_eq!(settled["state"], "processed", "{settled}");
        assert_eq!(stored_of(&daemon, FIRST).await, 0, "{link}: a conflict");
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
        extract_on(&daemon, opencode, links).await;
        let (stands, record) = record_of(&daemon, RULE).await;
        assert_eq!((stands, record.get("contested_by")), (row, None), "{link}");
        let (_, late) = record_of(&daemon, FIRST).await;
        let delivered = delivered_of(&daemon, FIRST).await;
        let replaces = link == "replaces";
        assert_eq!(
            (late.get("typed_before").is_some(), delivered),
            (replaces, usize::from(!replaces)),
            "{late}"
        );
        daemon.shutdown().await;
    }
}

/// One message states the rule again and, in a second paragraph, asks about it, while a message of OpenCode waits. The
/// answer gives the first paragraph as the rule's copy and the question as contesting it. The commit records the repeat
/// and passes the rule over for the contest, so the rule keeps its row and is shown with none. A commit that contests
/// each row which it did not write anew contests the rule in the message that states it.
#[tokio::test]
async fn a_message_that_states_a_rule_again_does_not_contest_it() {
    if ran_in_a_child("a_message_that_states_a_rule_again_does_not_contest_it") {
        return;
    }
    const ASKED: &str = "Is the staging server still on port 5000?";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    let (row, _) = record_of(&daemon, RULE).await;
    offer_on(&daemon, opencode, ("typed-2", "user", OTHER)).await;
    let both = format!("{RULE}\n\n{ASKED}");
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", &both)).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        let asked =
            json!({"content": ASKED, "quote": ASKED, "contests": [offered_id(offered, RULE)]});
        json!([copy(offered), asked])
    })
    .await;
    let (stands, record) = record_of(&daemon, RULE).await;
    assert_eq!(
        (
            stands,
            &record["stated_again"]["message"],
            record.get("contested_by")
        ),
        (row, &json!("typed-3"), None),
        "{record}"
    );
    assert_eq!(stored_of(&daemon, ASKED).await, 1, "the question is stored");
    daemon.shutdown().await;
}

/// A contested line keeps the day of its contest. The rule is stated on one day, contested by the user's statement of
/// another port a day later, and that statement is sent again two days after that, while a message of OpenCode waits.
/// The repeat is recorded beside the contesting statement, whose row stays, so the rule's record still names it, and the
/// rule's line in the block gives the day of the rule's first statement and, as its second date, the day of the
/// contest, which lies one day behind the first, or two where midnight fell between them, and not the day of the repeat,
/// at least three days behind it. The test steps the Kernel's clock in a child process of its own.
#[tokio::test]
async fn a_contested_line_keeps_the_day_of_its_contest_behind_a_repeat() {
    if ran_in_a_child("a_contested_line_keeps_the_day_of_its_contest_behind_a_repeat") {
        return;
    }
    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    kernel::test_clock::step(DAY_MS);
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", FIRST)).await;
    extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"contests": [offered_id(offered, RULE)]}),
    )
    .await;
    let (other, _) = record_of(&daemon, FIRST).await;
    let (_, contested) = record_of(&daemon, RULE).await;
    assert_eq!(contested["contested_by"]["memory"], other, "{contested}");
    kernel::test_clock::step(2 * DAY_MS);
    offer_on(&daemon, opencode, ("typed-3", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("typed-4", "user", FIRST)).await;
    extract_on(&daemon, PI_SESSION, none).await;
    let (again, repeated) = record_of(&daemon, FIRST).await;
    let (_, followed) = record_of(&daemon, RULE).await;
    assert_eq!(repeated["stated_again"]["message"], "typed-4", "{repeated}");
    assert_eq!(
        again, other,
        "the repeat leaves the contesting statement's row"
    );
    assert_eq!(followed["contested_by"]["memory"], again, "{followed}");
    let block = next_block(&daemon).await;
    let line = block.lines().find(|line| line.contains(RULE)).unwrap();
    let (_, dates) = line
        .split_once(" (stated ")
        .expect("the rule's line is dated");
    let (stated, rest) = dates
        .split_once("; contested ")
        .expect("the line shows a contest");
    let contest = &memories_of(&daemon, "explicit_search", FIRST).await[0]["object"];
    let contest = contest["created_commit_seq"].as_i64().unwrap();
    let first = followed["contested_by"]["stated_seq"].as_i64().unwrap();
    // The days are those of the commits' own times, whatever the clock did between them.
    let day = |seq: i64| {
        let at = daemon.store().commit_recorded_at(seq).unwrap().unwrap();
        let at = chrono::DateTime::from_timestamp_millis(at).unwrap();
        at.format("%Y-%m-%d").to_string()
    };
    assert_eq!(
        (stated, &rest[..10]),
        (&*day(first), &*day(contest)),
        "the dates of the statement and of its contest: {line}"
    );
    daemon.shutdown().await;
}

/// The message that waits last can stand in the queue that is read first. The user types an unrelated sentence in
/// Pi, whose call reaches no provider, then the rule in OpenCode, which is stored, then another port in OpenCode,
/// which waits, and then pastes the rule in Pi. OpenCode's other port waits behind the rule and ahead of the repeat,
/// so the repeat is recorded, and the other port, read next, replaces nothing. A daemon that keeps the waiting message
/// of the queue it read last judges the repeat behind Pi's first message, records nothing, and the late statement
/// replaces the rule. The rule here ends in two marks: the daemon's repeat quotes it as it is stored, since the
/// statement rule takes a quotation that stops ahead of its marks for a whole sentence only where one mark follows.
#[tokio::test]
async fn the_message_that_waits_last_is_found_in_whichever_queue_holds_it() {
    if ran_in_a_child("the_message_that_waits_last_is_found_in_whichever_queue_holds_it") {
        return;
    }
    const KEPT: &str = "Use port 5000 for the staging server!!";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", OTHER)).await;
    fail_the_next_call(&daemon).await;
    kernel::test_clock::step(-MINUTE_MS);
    offer_on(&daemon, opencode, ("typed-2", "user", KEPT)).await;
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, opencode, ("typed-3", "user", FIRST)).await;
    offer_on(&daemon, PI_SESSION, ("typed-4", "user", KEPT)).await;
    extract_on(&daemon, PI_SESSION, none).await;
    let (rule, stated) = record_of(&daemon, KEPT).await;
    assert_eq!(
        stated["stated_again"],
        json!({"session": SESSION, "message": "typed-4"}),
        "{stated}"
    );
    let prompt = extract_on(
        &daemon,
        opencode,
        |offered| json!({"replaces": offered_id(offered, KEPT)}),
    )
    .await;
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(
        (
            &record["typed_before"],
            delivered_of(&daemon, KEPT).await,
            delivered_of(&daemon, FIRST).await
        ),
        (&rule, 1, 0),
        "{record}"
    );
    daemon.shutdown().await;
}

/// The case inside one harness. A message of OpenCode waits ahead of everything. The rule is stored in Pi, the user
/// types another port there, whose call reaches no provider, and then pastes the rule again, which is read at once:
/// the message that waits last ahead of the repeat is Pi's own, typed behind the rule, so the repeat is recorded. The
/// other port is read next and replaces nothing. A daemon that looks for waiting messages in the other queues alone,
/// or stops at the first queue that holds one, judges the repeat behind OpenCode's message, records nothing, and the
/// late statement replaces the rule.
#[tokio::test]
async fn a_statement_whose_call_failed_replaces_no_rule_stated_again_meanwhile() {
    if ran_in_a_child("a_statement_whose_call_failed_replaces_no_rule_stated_again_meanwhile") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, opencode, ("typed-0", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", FIRST)).await;
    fail_the_next_call(&daemon).await;
    kernel::test_clock::step(-MINUTE_MS);
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", PASTED)).await;
    extract_on(&daemon, PI_SESSION, none).await;
    let (rule, stated) = record_of(&daemon, RULE).await;
    assert_eq!(stated["stated_again"]["message"], "typed-3", "{stated}");
    kernel::test_clock::step(MINUTE_MS + PAST_THE_BACKOFF_MS);
    let prompt = extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"replaces": offered_id(offered, RULE)}),
    )
    .await;
    assert_eq!(prompt["messages"][0]["text"], FIRST, "{prompt}");
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(
        (
            &record["typed_before"],
            delivered_of(&daemon, RULE).await,
            delivered_of(&daemon, FIRST).await
        ),
        (&rule, 1, 0),
        "{record}"
    );
    daemon.shutdown().await;
}

/// The plan that the user states twice in the tests below.
const PLAN: &str = "Next, move the retry budget into the client config.";
/// A plan of the same work, typed ahead of the repeat of [`PLAN`].
const OTHER_PLAN: &str = "Put the retry budget in the server config instead.";

/// An answer that classes the message's whole statement as work in progress.
fn a_plan(_: &Value) -> Value {
    json!({"lifetime": "current_work"})
}

/// The answer that names the offered [`PLAN`] as the copy of a message that states it.
fn a_copy_of_the_plan(offered: &Value) -> Value {
    json!({"lifetime": "current_work", "duplicate_of": offered_id(offered, PLAN)})
}

/// The user states a plan, another plan of the same work in the other harness, where it waits, and the first plan again.
/// The repeat writes no second row, and the plan's record names it, whether its answer names the plan as its copy or
/// holds no memory, where the user left out the closing mark too. The plan that waited is read last and names the first
/// under `replaces`. The user's last word is the
/// first plan, so it stays, and the other is kept for search as typed before it. A daemon that records a repeat of a
/// lasting rule alone reads the waiting plan as the newer one: it is delivered, and the first plan is on no surface.
#[tokio::test]
async fn a_plan_stated_again_outlives_the_late_extraction_of_another_plan() {
    if ran_in_a_child("a_plan_stated_again_outlives_the_late_extraction_of_another_plan") {
        return;
    }
    for in_pi in [true, false] {
        for (repeat, typed) in [
            (&a_copy_of_the_plan as Answer<'_>, PLAN),
            (&none, PLAN),
            (&none, PLAN.trim_end_matches('.')),
        ] {
            let daemon = start().await;
            let opencode = (bind_opencode(&daemon).await, SECOND);
            let (first, other) = if in_pi {
                (PI_SESSION, opencode)
            } else {
                (opencode, PI_SESSION)
            };
            offer_on(&daemon, first, ("typed-1", "user", PLAN)).await;
            extract_on(&daemon, first, a_plan).await;
            offer_on(&daemon, other, ("typed-2", "user", OTHER_PLAN)).await;
            offer_on(&daemon, first, ("typed-3", "user", typed)).await;
            extract_on(&daemon, first, repeat).await;
            let kept = record_of(&daemon, PLAN).await;
            let again = json!({"session": first.1, "message": "typed-3"});
            assert_eq!(
                (&kept.1["stated_again"], &kept.1["lifetime"]),
                (&again, &json!("current_work")),
                "{kept:?}"
            );

            let prompt = extract_on(
                &daemon,
                other,
                |offered| json!({"lifetime": "current_work", "replaces": offered_id(offered, PLAN)}),
            )
            .await;
            assert_eq!(prompt["messages"][0]["text"], OTHER_PLAN, "{prompt}");
            assert_eq!(record_of(&daemon, PLAN).await, kept);
            let (_, record) = record_of(&daemon, OTHER_PLAN).await;
            assert_eq!(
                (&record["typed_before"], &record["lifetime"]),
                (&kept.0, &json!("request")),
                "{record}"
            );
            assert_eq!(
                (
                    delivered_of(&daemon, PLAN).await,
                    delivered_of(&daemon, OTHER_PLAN).await
                ),
                (1, 0),
                "in Pi: {in_pi}"
            );
            let block = next_block(&daemon).await;
            assert!(
                block.contains(PLAN) && !block.contains(OTHER_PLAN),
                "{block}"
            );
            daemon.shutdown().await;
        }
    }
}

/// The plan that waited replaces an older plan of its own and names the repeated one as a further target. It takes the
/// older plan's place, and the repeated plan stays beside it. A daemon that asks the order of the first target alone
/// retires the repeated plan.
#[tokio::test]
async fn a_plan_stated_again_is_retired_by_no_plan_that_waited() {
    if ran_in_a_child("a_plan_stated_again_is_retired_by_no_plan_that_waited") {
        return;
    }
    const OLDEST: &str = "Then move the retry budget into the client config for the importer.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    for (id, plan) in [("typed-0", OLDEST), ("typed-1", PLAN)] {
        offer_on(&daemon, PI_SESSION, (id, "user", plan)).await;
        extract_on(&daemon, PI_SESSION, a_plan).await;
    }
    offer_on(&daemon, opencode, ("typed-2", "user", OTHER_PLAN)).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", PLAN)).await;
    extract_on(&daemon, PI_SESSION, a_copy_of_the_plan).await;
    let kept = record_of(&daemon, PLAN).await;
    extract_on(&daemon, opencode, |offered| {
        json!({"lifetime": "current_work", "replaces": offered_id(offered, OLDEST),
            "also_replaces": [offered_id(offered, PLAN)]})
    })
    .await;
    assert_eq!(record_of(&daemon, PLAN).await, kept);
    assert_eq!(
        (
            delivered_of(&daemon, PLAN).await,
            delivered_of(&daemon, OTHER_PLAN).await,
            stored_of(&daemon, OLDEST).await
        ),
        (1, 1, 0)
    );
    daemon.shutdown().await;
}

/// A repeat leaves a plan's row as it is, under its id, in two cases, whatever its answer says of it. Where no message
/// waits ahead of the repeat, none can be read late behind it. A contested plan stays contested, since a statement of
/// work in progress settles no contest. A daemon that writes the row anew for each repeat changes the id, and one that
/// takes the plan's repeat for a rule's lifts the contest.
#[tokio::test]
async fn a_repeat_leaves_a_plan_that_nothing_waits_behind_or_that_is_contested() {
    if ran_in_a_child("a_repeat_leaves_a_plan_that_nothing_waits_behind_or_that_is_contested") {
        return;
    }
    const OBSERVED: &str = "The client config holds no retry budget.";
    for contested in [false, true] {
        for repeat in [&a_copy_of_the_plan as Answer<'_>, &none] {
            let daemon = start().await;
            let opencode = (bind_opencode(&daemon).await, SECOND);
            offer_on(&daemon, PI_SESSION, ("typed-1", "user", PLAN)).await;
            extract_on(&daemon, PI_SESSION, a_plan).await;
            if contested {
                offer_on(&daemon, PI_SESSION, ("observed", "assistant", OBSERVED)).await;
                extract_on(
                    &daemon,
                    PI_SESSION,
                    |offered| json!({"contests": [offered_id(offered, PLAN)]}),
                )
                .await;
                offer_on(&daemon, opencode, ("typed-2", "user", OTHER_PLAN)).await;
            }
            let row = record_of(&daemon, PLAN).await;
            assert_eq!(row.1.get("contested_by").is_some(), contested, "{row:?}");
            offer_on(&daemon, PI_SESSION, ("typed-3", "user", PLAN)).await;
            extract_on(&daemon, PI_SESSION, repeat).await;
            assert_eq!(record_of(&daemon, PLAN).await, row, "{contested}");
            assert_eq!(delivered_of(&daemon, PLAN).await, 1, "{contested}");
            daemon.shutdown().await;
        }
    }
}

/// The user reports a plan finished and later states it again while another message waits. The ended row stays ended,
/// with no record of the repeat, and the repeat is a plan of its own, stored under its own message and delivered. A
/// daemon that records the repeat on the ended row delivers no plan, or lifts the end.
#[tokio::test]
async fn a_plan_stated_again_behind_its_end_is_a_plan_of_its_own() {
    if ran_in_a_child("a_plan_stated_again_behind_its_end_is_a_plan_of_its_own") {
        return;
    }
    const DONE: &str = "The retry budget is in the client config now.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", PLAN)).await;
    extract_on(&daemon, PI_SESSION, a_plan).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", DONE)).await;
    extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"lifetime": "status", "replaces": offered_id(offered, PLAN)}),
    )
    .await;
    let ended = record_of(&daemon, PLAN).await;
    assert!(ended.1["ended_by"].is_object(), "{ended:?}");
    offer_on(&daemon, opencode, ("waits", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", PLAN)).await;
    extract_on(&daemon, PI_SESSION, a_copy_of_the_plan).await;
    let rows = memories_of(&daemon, "explicit_search", PLAN).await;
    let (old, new): (Vec<_>, Vec<_>) = rows
        .iter()
        .partition(|row| row["object"]["object_id"] == ended.0);
    let ([old], [new]) = (old.as_slice(), new.as_slice()) else {
        panic!("the ended plan and the new one: {rows:?}");
    };
    let record = |row: &Value| -> Value {
        serde_json::from_str(row["decision"]["payload"]["rationale"].as_str().unwrap()).unwrap()
    };
    assert_eq!(record(old), ended.1);
    let stated = record(new);
    assert_eq!(
        (&stated["message"], stated.get("stated_again")),
        (&json!("typed-3"), None)
    );
    assert_eq!(delivered_of(&daemon, PLAN).await, 1);
    daemon.shutdown().await;
}

/// A message waits, and the answer for the one behind it classes its statement as work in progress and names a stored
/// statement as its copy. It is no repeat of that statement in three cases, and the row stays as it is: a rule in the
/// same words, which is no plan; a plan in other words; and the plan's words in an assistant's message, which are not
/// the user's. A daemon that records each such copy names on the row a message in which the user did not state it.
#[tokio::test]
async fn a_plan_is_recorded_on_no_rule_and_on_no_plan_of_other_words() {
    if ran_in_a_child("a_plan_is_recorded_on_no_rule_and_on_no_plan_of_other_words") {
        return;
    }
    let work = json!({"lifetime": "current_work"});
    for (stored, class, (role, typed)) in [
        (RULE, json!({}), ("user", RULE)),
        (PLAN, work.clone(), ("user", OTHER_PLAN)),
        (PLAN, work, ("assistant", PLAN)),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", stored)).await;
        extract_on(&daemon, PI_SESSION, |_| class.clone()).await;
        let (id, _) = record_of(&daemon, stored).await;
        let row = || async {
            let rows = memories_of(&daemon, "auto_inject", stored).await;
            let row = rows.iter().find(|row| row["object"]["object_id"] == id);
            row.map(|row| ["object", "decision"].map(|part| row[part].clone()))
        };
        let before = row().await;
        assert!(before.is_some(), "{stored} is delivered");
        offer_on(&daemon, opencode, ("waits", "user", OTHER)).await;
        offer_on(&daemon, PI_SESSION, ("typed-2", role, typed)).await;
        extract_on(
            &daemon,
            PI_SESSION,
            |offered| json!({"lifetime": "current_work", "duplicate_of": offered_id(offered, stored)}),
        )
        .await;
        assert_eq!(row().await, before, "{role}: {typed}");
        daemon.shutdown().await;
    }
}

/// A message waits, and the user states a plan again in a message that holds more than the plan. Where the answer quotes
/// the plan beside an unrelated paragraph and names it as its copy, the plan's record names the message. Where the plan
/// stands above a fenced block and the answer holds no memory, the row stays as it is: the daemon adds a repeat of a plan
/// only for a message that is the plan's words alone, and a block under them can say what the user asks of the plan.
#[tokio::test]
async fn a_plan_beside_other_words_is_stated_again_where_the_answer_names_it() {
    if ran_in_a_child("a_plan_beside_other_words_is_stated_again_where_the_answer_names_it") {
        return;
    }
    let quoted = |offered: &Value| {
        json!({"lifetime": "current_work", "content": PLAN, "quote": PLAN,
            "duplicate_of": offered_id(offered, PLAN)})
    };
    for (typed, answer, recorded) in [
        (
            format!("{PLAN}\n\nThe importer tests are slow today."),
            &quoted as Answer<'_>,
            true,
        ),
        (format!("{PLAN}\n\n```\nretries = 3\n```"), &none, false),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", PLAN)).await;
        extract_on(&daemon, PI_SESSION, a_plan).await;
        let before = record_of(&daemon, PLAN).await;
        offer_on(&daemon, opencode, ("waits", "user", OTHER)).await;
        offer_on(&daemon, PI_SESSION, ("typed-2", "user", &typed)).await;
        extract_on(&daemon, PI_SESSION, answer).await;
        let after = record_of(&daemon, PLAN).await;
        if recorded {
            assert_eq!(after.1["stated_again"]["message"], "typed-2", "{after:?}");
        } else {
            assert_eq!(after, before, "{typed}");
        }
        daemon.shutdown().await;
    }
}

/// The user marks a plan stale while the model answers for a message that states it again, and the answer holds no
/// memory. The Kernel then serves no approved plan of these words, so the commit writes the repeat as a statement of its
/// own. It is work in progress, as the plan was. A daemon whose repeat names no class writes a lasting rule, which the
/// next session is given among the project's rules.
#[tokio::test]
async fn a_repeat_of_a_plan_marked_stale_meanwhile_is_no_rule() {
    if ran_in_a_child("a_repeat_of_a_plan_marked_stale_meanwhile_is_no_rule") {
        return;
    }
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", PLAN)).await;
    extract_on(&daemon, PI_SESSION, a_plan).await;
    let (plan, _) = record_of(&daemon, PLAN).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", PLAN)).await;
    let work = next(&daemon).await;
    assert_eq!(work["state"], "work", "{work}");
    mark(&daemon, "mark_stale", &plan).await;
    assert_eq!(delivered_of(&daemon, PLAN).await, 0);
    let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
    answer["decisions"][0]["memories"] = json!([]);
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let rows = memories_of(&daemon, "auto_inject", PLAN).await;
    let [row] = rows.as_slice() else {
        panic!("the repeat is a statement of its own: {rows:?}");
    };
    let record = row["decision"]["payload"]["rationale"].as_str().unwrap();
    let record: Value = serde_json::from_str(record).unwrap();
    assert_eq!(
        (&record["message"], &record["lifetime"]),
        (&json!("typed-2"), &json!("current_work")),
        "{record}"
    );
    let block = next_block(&daemon).await;
    assert!(!block.contains("<PROJECT_RULES"), "{block}");
    daemon.shutdown().await;
}

/// A plan typed in Pi waits there while its newer plan, typed in OpenCode, is extracted. The answer for the older plan
/// then names the newer one under `replaces`. The message read last is not the newer plan: a rule that supersedes by the
/// order of extraction serves the older plan and leaves the newer one on no surface.
#[tokio::test]
async fn a_newer_plan_outlives_the_late_extraction_of_the_plan_it_replaces() {
    if ran_in_a_child("a_newer_plan_outlives_the_late_extraction_of_the_plan_it_replaces") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", PLAN)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", OTHER_PLAN)).await;
    extract_on(&daemon, opencode, a_plan).await;
    // What the row holds, its record and how it is served. Its read token names the commit that the read saw, so it is
    // left out.
    let served = |rows: Vec<Value>| {
        let [row] = rows.as_slice() else {
            panic!("one memory holds the newer plan: {rows:?}");
        };
        ["object", "decision", "visibility"].map(|part| row[part].clone())
    };
    let newer = served(memories_of(&daemon, "explicit_search", OTHER_PLAN).await);
    let (id, _) = record_of(&daemon, OTHER_PLAN).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        assert_eq!(offered[0]["current_work"], true, "{offered}");
        json!({"lifetime": "current_work", "replaces": offered[0]["id"]})
    })
    .await;
    assert_eq!(
        served(memories_of(&daemon, "explicit_search", OTHER_PLAN).await),
        newer,
        "the newer plan keeps its id, its revision, its approval and its record"
    );
    let older = memories_of(&daemon, "explicit_search", PLAN).await;
    assert_eq!(
        (
            &older[0]["visibility"],
            &older[0]["decision"]["payload"]["summary"]
        ),
        (&json!("labeled"), &json!(format!("User stated: {PLAN}"))),
        "{older:?}"
    );
    let (_, record) = record_of(&daemon, PLAN).await;
    assert_eq!(
        (&record["typed_before"], &record["lifetime"]),
        (&id, &json!("request")),
        "{record}"
    );
    for statement in [OTHER_PLAN, PLAN] {
        let (_, record) = record_of(&daemon, statement).await;
        for link in ["ended_by", "contested_by", "contests"] {
            assert_eq!(record.get(link), None, "{statement}: {record}");
        }
    }
    assert_eq!(
        (
            delivered_of(&daemon, OTHER_PLAN).await,
            delivered_of(&daemon, PLAN).await
        ),
        (1, 0)
    );
    let block = next_block(&daemon).await;
    let line = format!(r"\n{}: User stated: {OTHER_PLAN}\n", id.as_str().unwrap());
    assert!(block.contains(&line), "{block}");
    assert!(!block.contains(PLAN), "{block}");
    assert_drained(&daemon, 2).await;
    daemon.shutdown().await;
}
/// A repeat of a statement that nothing contests leaves the statement's row as a client holds it: its id, its revision,
/// its text and its record, on both surfaces, though a message waits between the two. So it is for a rule and for a
/// plan, and for a second repeat behind a further waiting message. A daemon that supersedes the statement to record its
/// repeat serves another row under another id, and the one that the client holds is gone.
#[tokio::test]
async fn a_repeat_of_an_uncontested_statement_leaves_its_row() {
    if ran_in_a_child("a_repeat_of_an_uncontested_statement_leaves_its_row") {
        return;
    }
    for (stated, class, repeat) in [
        (RULE, json!({}), &copy as Answer<'_>),
        (RULE, json!({}), &none),
        (
            PLAN,
            json!({"lifetime": "current_work"}),
            &a_copy_of_the_plan,
        ),
        (PLAN, json!({"lifetime": "current_work"}), &none),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", stated)).await;
        extract_on(&daemon, PI_SESSION, |_| class.clone()).await;
        let rows = || async {
            [
                memories_of(&daemon, "explicit_search", stated).await,
                memories_of(&daemon, "auto_inject", stated).await,
            ]
            .map(|rows| {
                let parts = |row: &Value| ["object", "decision"].map(|part| row[part].clone());
                rows.iter().map(parts).collect::<Vec<_>>()
            })
        };
        let held = rows().await;
        assert_eq!(held.each_ref().map(Vec::len), [1, 1], "{held:?}");
        for (waits, again) in [("typed-2", "typed-3"), ("typed-4", "typed-5")] {
            offer_on(&daemon, opencode, (waits, "user", OTHER)).await;
            offer_on(&daemon, PI_SESSION, (again, "user", stated)).await;
            extract_on(&daemon, PI_SESSION, repeat).await;
            assert_eq!(rows().await, held, "{again}: {stated}");
        }
        // The export, which holds rows alone, gives the repeat with the record of the row.
        let asked =
            support::kernel_daemon::envelope("kernel.project.export", daemon.project(), json!({}));
        let exported = daemon.call(asked).await;
        let own = |row: &&Value| held[0][0][0]["object_id"] == row["object_id"];
        let row = exported["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(own)
            .unwrap();
        let record = |row: &Value| {
            serde_json::from_str::<Value>(row["rationale"].as_str().unwrap()).unwrap()
        };
        let mut expected = record(&held[0][0][1]["payload"]);
        expected["stated_again"] = json!({"session": SESSION, "message": "typed-5"});
        assert_eq!(record(row), expected, "{stated}");
        daemon.shutdown().await;
    }
}
