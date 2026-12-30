//! Outside seat h364 (explore, fields), a probe that the statement census pointed at. It is no probe of the registry
//! and belongs to no case's table: it shows today's answer and asserts it, so that a changed answer fails here.
//!
//! The memory store's enqueue of a typed message counts the waiting sources of the caller's own queue and of the
//! whole store in one statement (`PENDING_COUNTS_SQL`, `crates/memory-store/src/memory_capture.rs`), and refuses at
//! 1,024 of its own or at 8,192 overall (`docs/host-wire-protocol.md`: "Limits are 1,024 pending sources per project,
//! counted apart for each principal and for the routes that name none, and 8,192 overall"). So where eight queues of
//! one data root are full, a ninth person's first typed message is refused with `queue_full` though nothing of that
//! person's waits: the answer tells of the others' queues, and the person's words are not queued.

use daemon::kernel_route_fixtures::route_request;
use serde_json::{Value, json};

use super::harness::{Session, Site, real_build};

/// The harness name and the serializer profile of the sessions, as case 1 opens them.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// The bound of one queue and of the whole store, as the wire document gives them.
const PER_QUEUE: usize = 1_024;
const OVERALL: usize = 8_192;

/// Offers the messages `from..to` of `session` to capture, 32 a request, and returns how many were accepted and the
/// state of the last answer.
async fn offer(session: &Session<'_>, from: usize, to: usize) -> (usize, Value) {
    let mut accepted = 0;
    let mut last = Value::Null;
    let mut next = from;
    while next < to {
        let end = (next + 32).min(to);
        let messages: Vec<Value> = (next..end)
            .map(|n| {
                let text = format!("{} keeps note {n} of the harbor ledger", session.id);
                json!({"id": format!("{}-m-{n}", session.id), "role": "user", "text": text})
            })
            .collect();
        let mut capture = route_request("memory.capture", &session.id, session.project);
        capture["messages"] = json!(messages);
        let answer = session.send(capture).await.expect("an answer");
        let taken = match answer["state"].as_str() {
            Some("accepted") => answer["jobs"].as_array().map_or(0, Vec::len),
            _ => answer["accepted"].as_array().map_or(0, Vec::len),
        };
        accepted += taken;
        last = answer;
        if last["state"] != "accepted" {
            break;
        }
        next = end;
    }
    (accepted, last)
}

/// The answer to `memory.capture.status` on the session's route.
async fn status(session: &Session<'_>) -> Value {
    let request = route_request("memory.capture.status", &session.id, session.project);
    session.send(request).await.expect("an answer")
}

#[tokio::test]
async fn h364_the_overall_bound_of_the_capture_queue_refuses_a_person_whose_own_queue_is_empty() {
    if real_build() {
        println!(
            "h364: not run on a real build's daemon, which gets no user configuration that names a model here"
        );
        return;
    }
    let (site, apart) = (Site::start().await, Site::start().await);
    site.name_a_model();
    apart.name_a_model();

    // Eight people of one data root, each in a project of their own, type until their queue is full.
    let mut filled = 0;
    for person in 0..OVERALL / PER_QUEUE {
        let project = site.project(&format!("app-{person}"));
        let name = format!("person-{person}");
        let id = format!("fill-{person}");
        let session = Session::open(&site, &project, PI, &id, Some(&name)).await;
        let (accepted, last) = offer(&session, 0, PER_QUEUE).await;
        assert_eq!(
            (accepted, &last["state"]),
            (PER_QUEUE, &json!("accepted")),
            "{name}: {last}"
        );
        filled += accepted;
        if person == 0 {
            // The queue's own bound, which the wire document gives: the 1,025th of one queue is refused.
            let (over, refused) = offer(&session, PER_QUEUE, PER_QUEUE + 1).await;
            println!("h364: the 1,025th message of person-0's own queue: {refused}");
            assert_eq!(
                (over, &refused["state"]),
                (0, &json!("queue_full")),
                "{refused}"
            );
        }
    }
    assert_eq!(filled, OVERALL);

    // A ninth person, in a project of their own, has typed nothing so far.
    let project = site.project("bobs-app");
    let bob = Session::open(&site, &project, PI, "bob-1", Some("bob")).await;
    let before = status(&bob).await;
    println!("h364: bob's memory.capture.status ahead of his first message: {before}");
    assert_eq!(before["pending"], 0, "{before}");
    let (accepted, refused) = offer(&bob, 0, 1).await;
    println!("h364: bob's first typed message, on the data root that the eight share: {refused}");
    let after = status(&bob).await;
    println!("h364: bob's memory.capture.status behind it: {after}");
    assert_eq!(
        (accepted, &refused["state"], &after["pending"]),
        (0, &json!("queue_full"), &json!(0)),
        "{refused}; {after}"
    );

    // The control: the same route and message under a data root of his own.
    let own_project = apart.project("bobs-app");
    let own = Session::open(&apart, &own_project, PI, "bob-1", Some("bob")).await;
    let (accepted, taken) = offer(&own, 0, 1).await;
    println!("h364: the same message under a data root of bob's own: {taken}");
    assert_eq!(
        (accepted, &taken["state"]),
        (1, &json!("accepted")),
        "{taken}"
    );
}

/// The harness name and the serializer profile of OpenCode's sessions, as case 1 opens them for 1.19 to 1.22.
const OPENCODE: (&str, &str) = ("opencode", "opencode-aisdk");

/// A line of alice's profile that no other text of the probe holds.
const PROFILE: &str = "alice signs her mails as the harbor master of the east pier";

/// The texts that the pass's answer inserts, joined: the blocks that the session's model is given.
fn inserted(answer: &Value) -> String {
    let mut texts = Vec::new();
    fn walk(value: &Value, texts: &mut Vec<String>) {
        match value {
            Value::String(text) => texts.push(text.clone()),
            Value::Array(values) => values.iter().for_each(|value| walk(value, texts)),
            Value::Object(members) => members.values().for_each(|value| walk(value, texts)),
            _ => {}
        }
    }
    walk(&answer["operations"], &mut texts);
    texts.join("\n")
}

/// The memory store keeps the user's profile in a table with no project, principal or session (`user_memories`), which
/// `state_sync` replaces whole (`replace_authority_user_profile_tx`) and every pass that injects memory reads whole
/// (`load_active_user_memories`, the statement `SELECT content FROM user_memories WHERE status = 'active'`). So the
/// profile that one person's route imports is served to another person's session of another project on that data root.
#[tokio::test]
async fn h364_a_profile_that_one_route_imports_is_served_to_every_session_of_the_data_root() {
    let (site, apart) = (Site::start().await, Site::start().await);
    let (hers, his) = (site.project("alices-app"), site.project("bobs-app"));

    // alice's session, whose route names her, sends a pass and then imports her profile, as `state_sync` takes it.
    let alice = Session::open(&site, &hers, OPENCODE, "alice-1", Some("alice")).await;
    alice
        .say(&[("a-1", "Please tidy the README headings.")])
        .await;
    let import =
        json!({"shadow_generation": 0, "expected_shadow_seq": 0, "user_profile": [PROFILE]});
    let imported = alice.call("state_sync", import.clone()).await;
    println!("h364: alice's state_sync with her profile: {imported:?}");
    assert_eq!(imported.expect("an answer")["ok"], true);

    // bob's session of another project, whose route names him, sends its first pass.
    let bob = Session::open(&site, &his, OPENCODE, "bob-1", Some("bob")).await;
    let served = bob
        .say(&[("b-1", "Please list the open pull requests.")])
        .await;
    let block = inserted(&served);
    let line = block.lines().find(|line| line.contains(PROFILE));
    println!("h364: the line of bob's first pass that holds alice's profile: {line:?}");
    let profile = block.find("<user-profile>").map(|at| &block[at..]);
    let profile = profile.and_then(|text| text.split_once("</user-profile>").map(|(held, _)| held));
    println!("h364: the profile section of bob's first pass: {profile:?}");
    assert!(
        block.contains(PROFILE),
        "bob's pass holds none of alice's profile: {served}"
    );

    // A session that names nobody, in a third project, is served it as well.
    let third = site.project("carols-app");
    let nobody = Session::open(&site, &third, OPENCODE, "carol-1", None).await;
    let served = nobody.say(&[("c-1", "Please run the unit tests.")]).await;
    println!(
        "h364: a session of a third project that names nobody is served it: {}",
        inserted(&served).contains(PROFILE)
    );
    assert!(inserted(&served).contains(PROFILE), "{served}");

    // bob's route replaces the profile of the whole store: alice's next session is served his line and not hers.
    let his_line = "bob reads his mail at the ferry office";
    let replaced =
        json!({"shadow_generation": 0, "expected_shadow_seq": 0, "user_profile": [his_line]});
    let answer = bob.call("state_sync", replaced).await;
    println!("h364: bob's state_sync with a profile of his own: {answer:?}");
    let again = Session::open(&site, &hers, OPENCODE, "alice-2", Some("alice")).await;
    let served = inserted(&again.say(&[("a-2", "Please tidy the changelog.")]).await);
    println!(
        "h364: alice's second session holds her own line: {}, bob's line: {}",
        served.contains(PROFILE),
        served.contains(his_line)
    );
    assert!(
        served.contains(his_line) && !served.contains(PROFILE),
        "{served}"
    );

    // The control: bob's session under a data root of his own is served nothing of alice's.
    let own_project = apart.project("bobs-app");
    let own = Session::open(&apart, &own_project, OPENCODE, "bob-1", Some("bob")).await;
    let served = inserted(
        &own.say(&[("b-1", "Please list the open pull requests.")])
            .await,
    );
    println!(
        "h364: under a data root of bob's own his pass holds alice's line: {}",
        served.contains(PROFILE)
    );
    assert!(!served.contains(PROFILE), "{served}");
}
