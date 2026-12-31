//! The outside seat h453 (explore, fields): three exercises of situations that the history of operations showed no
//! row of the fault registry to reach. Each drives a gateway process on the site's daemon as a host does, asserts
//! what a gateway must do by the contract, and prints what it answered; the history that `EIDNARA_OP_HISTORY` names
//! is the record of what the daemon met. `H453_NOTES` sets how many notes the workspace holds, so how long a Find
//! that matches none of them reads.

use std::time::Duration;

use rustix::process::Signal;
use serde_json::{Value, json};

use super::harness::{Site, Who};
use super::support::gateway_process::handle_of;

fn notes() -> usize {
    let count = std::env::var("H453_NOTES").ok();
    count.and_then(|count| count.parse().ok()).unwrap_or(200)
}

/// A workspace of `notes()` notes, none of which holds the word `zebra`, and a gateway bound to it that lists `end`.
/// The notes are written as a plugin's memory tool writes, 250 to a commit, at the root of the unmapped workspace.
async fn filled(site: &Site) -> (super::support::gateway_process::GatewayProcess, String) {
    let bob = Who::new("team-x", "bob");
    let root = portable_gateway::unmapped_root("team-x");
    let numbers: Vec<usize> = (0..notes()).collect();
    for (batch, numbers) in numbers.chunks(250).enumerate() {
        let operations = (numbers.iter())
            .map(|number| {
                let summary = format!(
                    "note {number} of the harbor ledger holds the word quay and the number {number}"
                );
                json!({"op": "insert_decision", "spec": {
                    "decision_id": format!("dec-bulk-{number}"),
                    "object_id": format!("bulk-{number}"),
                    "domain_id": "memory",
                    "decision_kind": "DECISION",
                    "payload": {"summary": summary, "rationale": ""},
                    "source_id": "eidnara_memory",
                    "source_revision": 1,
                }})
            })
            .collect();
        let answer = site
            .plugin_commit(&root, &format!("bulk-{batch}"), operations, None)
            .await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    op_history::mark("test", "filled", &format!("notes={}", notes()));
    let mut his = site.gateway(1).await;
    let bind = portable_contract::BindRequest {
        versions: vec![2],
        operations: ["find", "read", "end"].map(str::to_owned).to_vec(),
        ..bob.request("b-1")
    };
    let bound = his.exchange(&json!({ "bind": bind }));
    let handle = handle_of(&bound, "b-1");
    (his, handle)
}

fn find(request_id: &str, handle: &str, query: &str, deadline_ms: u32) -> String {
    let find = json!({"find": {"request_id": request_id, "handle": handle, "query": query, "sources": ["memory"],
        "limit": 8, "deadline_ms": deadline_ms}});
    find.to_string()
}

/// An `end` of the binding is written in one write with a Find that reads the whole workspace, so it arrives while the
/// Find is in flight. The contract has the gateway answer the Find first.
#[tokio::test]
async fn h453_an_end_arrives_while_a_find_is_in_flight() {
    let site = Site::start().await;
    let (mut his, handle) = filled(&site).await;
    let end = json!({"end": {"request_id": "u-1", "handle": handle}}).to_string();
    let lines = format!(
        "{}\n{end}\n{}",
        find("f-1", &handle, "zebra", 5000),
        find("f-2", &handle, "quay", 5000)
    );
    op_history::mark("test", "sent", "find+end+find");
    his.send(lines.as_bytes());
    let (found, ended, behind) = (his.answer(), his.answer(), his.answer());
    println!("h453 end-in-flight, the Find ahead of the end: {found}");
    println!("h453 end-in-flight, the end: {ended}");
    println!("h453 end-in-flight, the Find behind the end: {behind}");
    assert_eq!(found["request_id"], "f-1");
    assert_eq!(ended, json!({"request_id": "u-1", "outcome": "ended"}));
    assert_eq!(behind["sources"][0]["outcome"], "denied", "{behind}");
}

/// A gateway is ended by SIGKILL while its Find reads the workspace: what the daemon does with the request that it
/// is serving for a route whose caller is gone stands in the history.
#[tokio::test]
async fn h453_a_gateway_is_killed_while_a_find_is_in_flight() {
    let wait = std::env::var("H453_KILL_AFTER_MS").ok();
    let wait = wait.and_then(|wait| wait.parse().ok()).unwrap_or(20);
    let site = Site::start().await;
    let (mut his, handle) = filled(&site).await;
    // The control: the Find that the next gateway sends, answered ahead of the kill.
    let ahead: Value =
        his.exchange(&serde_json::from_str(&find("c-1", &handle, "quay", 5000)).unwrap());
    op_history::mark("test", "sent", "find");
    his.send(find("f-1", &handle, "zebra", 5000).as_bytes());
    tokio::time::sleep(Duration::from_millis(wait)).await;
    op_history::mark("test", "kill", &format!("after_ms={wait}"));
    his.signal(Signal::KILL);
    // The daemon learns of the end from the connection; a second's wait lets its lines reach the history.
    tokio::time::sleep(Duration::from_secs(1)).await;
    op_history::mark("test", "waited", "1s");
    // The workspace is served to the next gateway as before.
    let (mut next, handle) = site.bound(1, &Who::new("team-x", "bob")).await;
    let again: Value =
        next.exchange(&serde_json::from_str(&find("f-2", &handle, "quay", 5000)).unwrap());
    println!(
        "h453 killed-in-flight, the Find ahead of the kill: results={} sources={}",
        ahead["results"].as_array().map_or(0, Vec::len),
        ahead["sources"]
    );
    println!(
        "h453 killed-in-flight, the next gateway's Find: results={} sources={}",
        again["results"].as_array().map_or(0, Vec::len),
        again["sources"]
    );
    assert_eq!(
        (&again["results"], &again["sources"]),
        (&ahead["results"], &ahead["sources"]),
        "the workspace answers as ahead of the kill"
    );
}

/// A Find whose deadline ends while it reads the workspace: the gateway's call on the daemon carries what is left of
/// the budget as its limit, and the history tells whether the daemon's request went on behind a call given up.
#[tokio::test]
async fn h453_a_deadline_ends_a_find_in_flight() {
    let site = Site::start().await;
    let (mut his, handle) = filled(&site).await;
    let deadlines = [1, 2, 5, 10, 20, 50, 100, 200, 400, 5000];
    for (id, deadline_ms) in deadlines
        .iter()
        .enumerate()
        .map(|(at, ms)| (format!("d-{at}"), *ms))
    {
        op_history::mark("test", "sent", &format!("find deadline_ms={deadline_ms}"));
        let asked = std::time::Instant::now();
        let answer: Value =
            his.exchange(&serde_json::from_str(&find(&id, &handle, "zebra", deadline_ms)).unwrap());
        let took_us = asked.elapsed().as_micros();
        println!(
            "h453 deadline {deadline_ms} ms: took_us={took_us} results={} sources={}",
            answer["results"].as_array().map_or(0, Vec::len),
            answer["sources"]
        );
    }
}

/// A correction of the one note that holds the query's word is committed while a Find for that word reads the
/// workspace. The note stands at every instant, as its first revision or as its second, so an answer that reports the
/// source `complete` and holds neither would have lost it.
#[tokio::test]
async fn h453_a_correction_lands_while_a_find_is_in_flight() {
    use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, seed_as};
    let wait = std::env::var("H453_CORRECT_AFTER_MS").ok();
    let wait = wait.and_then(|wait| wait.parse().ok()).unwrap_or(30);
    let site = Site::start().await;
    let bob = Who::new("team-x", "bob");
    // The oldest row of the workspace, so the Find reads every page before its scan ends.
    let first = site
        .write(&bob, "stripe", "the zebra crossing stands at the east gate")
        .await;
    let (mut his, handle) = filled(&site).await;
    let ask =
        |id: &str| -> Value { serde_json::from_str(&find(id, &handle, "zebra", 5000)).unwrap() };
    let control = his.exchange(&ask("c-1"));
    println!("h453 correction-in-flight, a Find with nothing beside it: {control}");
    op_history::mark("test", "sent", "find");
    his.send(find("f-1", &handle, "zebra", 5000).as_bytes());
    tokio::time::sleep(Duration::from_millis(wait)).await;
    op_history::mark("test", "correct", &format!("after_ms={wait}"));
    let correction = SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", "the zebra crossing stands at the west gate"),
        writer: "bob",
    };
    let corrected = seed_as(
        &site.config(),
        &bob.request("seed"),
        &correction,
        SeedStanding::Authored,
    )
    .await;
    let corrected = corrected.expect("the correction is written");
    op_history::mark("test", "corrected", "");
    let during = his.answer();
    println!("h453 correction-in-flight, the first revision: {first:?}; the second: {corrected:?}");
    println!("h453 correction-in-flight, the Find in flight at the correction: {during}");
    let after = his.exchange(&ask("f-2"));
    println!("h453 correction-in-flight, the Find behind it: {after}");
    let read = |id: &str, written: &portable_gateway::Written| {
        json!({"read": {"request_id": id, "handle": handle, "source": "memory", "key": first.object_id,
            "revision": written.revision, "deadline_ms": 5000}})
    };
    let old = his.exchange(&read("r-1", &first));
    let new = his.exchange(&read("r-2", &corrected));
    println!("h453 correction-in-flight, a Read of the first revision: {old}");
    println!("h453 correction-in-flight, a Read of the second revision: {new}");
}

/// The site's daemon is ended with SIGKILL while a writer sends one statement behind another, `H453_ROUNDS` times, each
/// at another instant. Behind each start the statement that had no answer is sent again twice, and each statement
/// that had one is sent again once: a repeat answers the memory of its first send, and at the end the workspace
/// holds one memory for each statement. Whether a kernel commit was in flight at a kill stands in the history.
#[tokio::test]
async fn h453_a_daemon_is_killed_while_a_writer_commits() {
    use std::cell::Cell;

    use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, Written, seed_as};
    let rounds = std::env::var("H453_ROUNDS").ok();
    let rounds: u64 = rounds.and_then(|rounds| rounds.parse().ok()).unwrap_or(6);
    let mut site = Site::start().await;
    let bob = Who::new("team-x", "bob");
    let bind = bob.request("seed");
    let text = |number: u64| format!("note {number} of the harbor ledger");
    let put = async |site: &Site, number: u64| {
        let (name, text) = (format!("n-{number}"), text(number));
        let statement = SeedStatement::Put {
            name: &name,
            memory: SeedMemory::tool("DECISION", &text),
            writer: "bob",
        };
        seed_as(&site.config(), &bind, &statement, SeedStanding::Authored).await
    };
    let mut written: Vec<(u64, Written)> = Vec::new();
    let (mut next, mut unanswered_rounds) = (0_u64, 0_u64);
    for round in 0..rounds {
        let wait = Duration::from_millis(15 + (round * 7) % 45);
        let stop = Cell::new(false);
        let config = site.config();
        let writer = async {
            let mut acknowledged = Vec::new();
            let mut number = next;
            while !stop.get() {
                let (name, text) = (format!("n-{number}"), text(number));
                let statement = SeedStatement::Put {
                    name: &name,
                    memory: SeedMemory::tool("DECISION", &text),
                    writer: "bob",
                };
                op_history::mark("test", "put", &name);
                match seed_as(&config, &bind, &statement, SeedStanding::Authored).await {
                    Ok(memory) => {
                        op_history::mark("test", "acknowledged", &name);
                        acknowledged.push((number, memory));
                        number += 1;
                    }
                    Err(error) => {
                        op_history::mark("test", "unanswered", &format!("{name} {error:?}"));
                        return (acknowledged, Some(number));
                    }
                }
            }
            (acknowledged, None)
        };
        let killer = async {
            tokio::time::sleep(wait).await;
            stop.set(true);
            op_history::mark(
                "test",
                "kill",
                &format!("round={round} after_ms={}", wait.as_millis()),
            );
            site.kill_and_start_again().await;
            op_history::mark("test", "started_again", "");
        };
        let ((acknowledged, unanswered), ()) = tokio::join!(writer, killer);
        next += acknowledged.len() as u64;
        // Each statement that this round answered ahead of the kill answers the same memory behind it.
        for (number, memory) in &acknowledged {
            let again = put(&site, *number)
                .await
                .expect("an answered statement, sent again");
            assert_eq!(
                &again, memory,
                "n-{number} answers another memory behind the kill"
            );
        }
        written.extend(acknowledged);
        if let Some(number) = unanswered {
            unanswered_rounds += 1;
            op_history::mark("test", "again", &format!("n-{number}"));
            let first = put(&site, number)
                .await
                .expect("the statement with no answer, sent again");
            let second = put(&site, number)
                .await
                .expect("the same statement, a third time");
            assert_eq!(
                first, second,
                "a repeat answers the memory of the send before it"
            );
            written.push((number, first));
            next += 1;
        }
    }
    // Behind the last kill every statement of the run answers its memory once more.
    for (number, memory) in &written {
        let again = put(&site, *number)
            .await
            .expect("a statement of the run, sent again at its end");
        assert_eq!(
            &again, memory,
            "n-{number} answers another memory at the end"
        );
    }
    let held = site
        .plugin_read(&portable_gateway::unmapped_root("team-x"))
        .await;
    let mut summaries: Vec<&String> = held.memories.values().collect();
    summaries.sort();
    let mut expected: Vec<String> = (0..next).map(text).collect();
    expected.sort();
    assert_eq!(
        summaries,
        expected.iter().collect::<Vec<_>>(),
        "one memory for each statement"
    );
    println!(
        "h453 killed-while-committing: rounds={rounds} statements={next} rounds_with_a_statement_unanswered={unanswered_rounds} memories={}",
        held.memories.len()
    );
}

/// The site's daemon is ended with SIGKILL while a plugin's route offers one typed message behind another to capture,
/// `H453_ROUNDS` times. Behind each start the offer that had no answer is sent again twice and each offer that had
/// one is sent again once: a repeat answers the job of its first send, and at the end capture's queue holds each
/// message once. Whether a `memory.capture` was in flight at a kill stands in the history.
#[tokio::test]
async fn h453_a_daemon_is_killed_while_typed_messages_are_offered() {
    use std::cell::Cell;
    use std::path::Path;

    use daemon::kernel_route_fixtures::{route_identity, route_request};
    use host_runtime::{Client, ClientRoute, RouteTarget, TargetKind};

    use super::harness::Session;
    use super::support::direct_host::try_request_json;

    const SESSION: &str = "h453-typed";
    async fn route(connection_file: &Path, project: &Path) -> (Client, ClientRoute) {
        let client = Client::connect(connection_file.to_path_buf()).await;
        let client = client.expect("the writer's client connects");
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(project, "pi", SESSION);
        identity.principal = Some("alice".to_owned());
        let route = client.open_route(target, identity).await;
        (client, route.expect("the writer's route opens"))
    }
    let offer = |project: &Path, number: u64| {
        let mut capture = route_request("memory.capture", SESSION, project);
        let text = format!("Keep rule {number} of the harbor ledger.");
        capture["messages"] =
            json!([{"id": format!("typed-{number}"), "role": "user", "text": text}]);
        capture
    };
    let rounds = std::env::var("H453_ROUNDS").ok();
    let rounds: u64 = rounds.and_then(|rounds| rounds.parse().ok()).unwrap_or(6);
    let mut site = Site::start().await;
    site.name_a_model();
    let project = site.project("berth-app");
    let connection_file = site.config().connection_file().to_path_buf();
    let mut answered: Vec<(u64, Value)> = Vec::new();
    let (mut next, mut unanswered_rounds) = (0_u64, 0_u64);
    for round in 0..rounds {
        let wait = Duration::from_millis(10 + (round * 7) % 45);
        let stop = Cell::new(false);
        let (client, open) = route(&connection_file, &project).await;
        let writer = async {
            let mut taken = Vec::new();
            let mut number = next;
            // Capture's queue takes 1,024 waiting messages of a project, and nothing here takes work from it.
            while !stop.get() && number < 1_000 {
                op_history::mark("test", "offer", &format!("typed-{number}"));
                match try_request_json(&client, open, offer(&project, number)).await {
                    Ok(answer) => {
                        assert_eq!(answer["state"], "accepted", "typed-{number}: {answer}");
                        taken.push((number, answer));
                        number += 1;
                    }
                    Err(error) => {
                        op_history::mark(
                            "test",
                            "unanswered",
                            &format!("typed-{number} {}", error.code()),
                        );
                        return (taken, Some(number));
                    }
                }
            }
            (taken, None)
        };
        let killer = async {
            tokio::time::sleep(wait).await;
            stop.set(true);
            op_history::mark(
                "test",
                "kill",
                &format!("round={round} after_ms={}", wait.as_millis()),
            );
            site.kill_and_start_again().await;
            op_history::mark("test", "started_again", "");
        };
        let ((taken, unanswered), ()) = tokio::join!(writer, killer);
        next += taken.len() as u64;
        let (client, open) = route(&connection_file, &project).await;
        let again = async |number: u64| {
            let answer = try_request_json(&client, open, offer(&project, number)).await;
            answer.unwrap_or_else(|error| panic!("typed-{number}, offered again: {error}"))
        };
        // Each offer that this round answered ahead of the kill answers the same job behind it.
        for (number, answer) in &taken {
            assert_eq!(
                &again(*number).await,
                answer,
                "typed-{number} answers another job behind the kill"
            );
        }
        answered.extend(taken);
        if let Some(number) = unanswered {
            unanswered_rounds += 1;
            op_history::mark("test", "again", &format!("typed-{number}"));
            let (first, second) = (again(number).await, again(number).await);
            assert_eq!(first["state"], "accepted", "typed-{number}: {first}");
            assert_eq!(
                first, second,
                "a repeat answers the job of the offer before it"
            );
            answered.push((number, first));
            next += 1;
        }
    }
    // Behind the last kill every offer of the run answers its job once more.
    {
        let (client, open) = route(&connection_file, &project).await;
        for (number, answer) in &answered {
            let again = try_request_json(&client, open, offer(&project, *number)).await;
            let again = again.unwrap_or_else(|error| panic!("typed-{number}, at the end: {error}"));
            assert_eq!(
                &again, answer,
                "typed-{number} answers another job at the end"
            );
        }
    }
    let session = Session::open(
        &site,
        &project,
        ("pi", "owned-llmrunner"),
        SESSION,
        Some("alice"),
    )
    .await;
    let queued = session.queued();
    let mut expected: Vec<(String, String)> = (0..next)
        .map(|number| {
            (
                format!("typed-{number}"),
                format!("Keep rule {number} of the harbor ledger."),
            )
        })
        .collect();
    expected.sort();
    assert_eq!(queued, expected, "capture's queue holds each message once");
    println!(
        "h453 killed-while-offering: rounds={rounds} messages={next} rounds_with_an_offer_unanswered={unanswered_rounds} queued={}",
        queued.len()
    );
}

/// `H453_FINDS_AHEAD` Finds that each return the one note of their word, then an `end` of the binding, in one write:
/// how many of the Finds the gateway answers with that note behind the `end`'s arrival, how many it sheds, and how
/// long the `end` waits. The contract has the gateway work the lines in their order.
#[tokio::test]
async fn h453_an_end_waits_behind_the_finds_ahead_of_it() {
    let ahead = std::env::var("H453_FINDS_AHEAD").ok();
    let ahead: usize = ahead.and_then(|ahead| ahead.parse().ok()).unwrap_or(12);
    let site = Site::start().await;
    let bob = Who::new("team-x", "bob");
    let stripe = site
        .write(&bob, "stripe", "the zebra crossing stands at the east gate")
        .await;
    let (mut his, handle) = filled(&site).await;
    let mut lines: Vec<String> = (1..=ahead)
        .map(|sent| find(&format!("f-{sent}"), &handle, "zebra", 5000))
        .collect();
    lines.push(json!({"end": {"request_id": "u-1", "handle": handle}}).to_string());
    op_history::mark("test", "sent", &format!("finds={ahead} end"));
    let written = std::time::Instant::now();
    his.send(lines.join("\n").as_bytes());
    let (mut with_the_note, mut shed, mut other) = (0, 0, 0);
    for sent in 1..=ahead {
        let answer = his.answer();
        assert_eq!(answer["request_id"], format!("f-{sent}"), "{answer}");
        let results = answer["results"].as_array().map_or(0, Vec::len);
        match (results, answer["sources"][0]["outcome"].as_str()) {
            (1, Some("complete")) => {
                assert_eq!(answer["results"][0]["key"], stripe.object_id, "{answer}");
                with_the_note += 1;
            }
            (0, Some("unavailable")) => shed += 1,
            _ => other += 1,
        }
    }
    let ended = his.answer();
    let waited_ms = written.elapsed().as_millis();
    assert_eq!(ended, json!({"request_id": "u-1", "outcome": "ended"}));
    println!(
        "h453 end-behind-finds: finds_ahead={ahead} answered_with_the_note={with_the_note} unavailable={shed} other={other} the_end_answered_ms={waited_ms}"
    );
}
