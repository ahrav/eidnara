//! The tool mode's third tool, `memory_write`, as a process over the fixture daemon: what its three forms do, what a call
//! cannot name, and each answer word of a `write` beside a plain gateway's answer. `tools.rs` has the listing, the
//! launches without the tool and the memory switch.

use serde_json::{Value, json};

use super::Daemon;
use super::captured::{STATED, capture_for};
use super::process::started;
use super::tools::{action, answered, call, compared, outcomes, refusal, result, writing_launch};
use super::write_effects::{
    Pair, WORKSPACE, actors, correct, first_pass, named, next, object_of, pair_of, protect, put,
    retire,
};
use crate::support::gateway_process::{GatewayProcess as Process, handle_of, holds_a_handle};

/// The arguments of the write `write_id` of `form`.
fn arguments(write_id: &str, form: &Value) -> Value {
    let mut arguments = form.clone();
    arguments["source"] = json!("memory");
    arguments["write_id"] = json!(write_id);
    arguments
}

/// The contract's answer to a call of `memory_write`, less its request id.
fn answer_of(server: &mut Process, arguments: &Value) -> Value {
    let line = call(1, "memory_write", &arguments.to_string());
    let mut answer = result(server, &line)["structuredContent"].take();
    answer.as_object_mut().unwrap().remove("request_id");
    answer
}

/// The contract's answer to a call of `memory_read` for `pair`.
fn read(server: &mut Process, (key, revision): &Pair) -> Value {
    let pair = json!({"source": "memory", "key": key, "revision": revision});
    let line = call(2, "memory_read", &pair.to_string());
    result(server, &line)["structuredContent"].take()
}

/// O5.1, R4: a statement is recorded, corrected and retired by calls alone, each `written` with its pair and one commit,
/// and each sent again, also through a second server, with the same answer and no commit. A stale pair is answered with
/// the pair that stands. The record reads as an assistant's statement by the launch's principal, under a category that is
/// none of the plugins', and a search finds it. The next session's memory block holds what the person typed and nothing
/// of the statement. A mode that made a `write_id` of its own would commit twice, and one that wrote as a seeding
/// statement does would leave another kind or author.
#[tokio::test]
async fn a_statement_is_recorded_corrected_and_retired_through_the_tool() {
    let daemon = Daemon::start().await;
    capture_for(&daemon, None).await;
    let launch = writing_launch(WORKSPACE).to_string();
    let first_server = started(&daemon, &["--tools", &launch]).await;
    let second = Process::start(daemon.fixture.root(), &["--tools", &launch]);
    let mut servers = [first_server, second];
    // Capture commits in its own time, so the count is of the commits that `write`s made.
    let commits = || actors(&daemon).len();
    let mut made = commits();
    let mut write = |servers: &mut [Process], write_id: &str, form: &Value| {
        let asked = arguments(write_id, form);
        let answer = answer_of(&mut servers[0], &asked);
        made += 1;
        assert_eq!(commits(), made, "{answer}");
        for server in servers {
            assert_eq!(answer_of(server, &asked), answer, "sent again");
        }
        assert_eq!(commits(), made, "a write sent again commits nothing");
        pair_of(&answer)
    };
    let mut recorded = put("a velvet harbor");
    recorded["put"]["content"]["category"] = json!("a made-up kind");
    let first = write(&mut servers, "a-lamp", &recorded);
    assert_eq!(first.1, 1);
    let statement = read(&mut servers[0], &first);
    assert_eq!(statement["content"], recorded["put"]["content"]);
    // Of a category that the block shows, as the person's rule is.
    let mut correction = correct(&first, "a velvet quay");
    correction["correct"]["content"]["category"] = json!("CONSTRAINTS");
    let corrected = write(&mut servers, "a-stool", &correction);
    assert_eq!(corrected, next(&first));

    let statement = read(&mut servers[0], &corrected);
    assert_eq!(statement["content"]["summary"], "a velvet quay");
    let provenance = &statement["provenance"];
    assert_eq!(provenance["source_kind"], "assistant", "{statement}");
    assert_eq!(provenance["author"], "p-1", "{statement}");
    let query = json!({"query": "velvet", "sources": ["memory"], "limit": 8});
    let line = call(3, "memory_find", &query.to_string());
    let found = result(&mut servers[0], &line)["structuredContent"].take();
    assert_eq!(found["results"][0]["key"], corrected.0, "{found}");
    let (pass, block) = first_pass(&daemon, "the-next-session", None).await;
    assert!(block.contains(STATED), "{block}");
    assert!(!pass.contains("velvet"), "{pass}");

    let standing = commits();
    for stale in [correct(&first, "a velvet pier"), retire(&first)] {
        let answer = answer_of(&mut servers[0], &arguments("a-shelf", &stale));
        assert_eq!(answer, named("changed", &corrected));
    }
    assert_eq!(commits(), standing, "a stale pair commits nothing");
    let asked = arguments("a-shelf", &retire(&corrected));
    assert_eq!(
        answer_of(&mut servers[0], &asked),
        named("written", &corrected)
    );
    assert_eq!(commits(), standing + 1);
    assert_eq!(
        answer_of(&mut servers[1], &asked),
        named("written", &corrected)
    );
    assert_eq!(commits(), standing + 1);
    assert_eq!(read(&mut servers[0], &corrected)["outcome"], "missing");
    assert_eq!(servers.map(|server| server.finish().0), [0, 0]);
}

/// I2, I5: a call that gives a member of the mode's own, a member twice, no form, two forms or a member that no form has is
/// `malformed_request` as an error of the result, its sentence names the rule and where it was broken, and nothing is
/// committed. The good call behind them is the control: it is written. A mode that wrote the
/// caller's members over its own, or that parsed the arguments and wrote them anew, would serve one of these calls.
#[tokio::test]
async fn a_write_that_names_an_authority_or_breaks_a_form_commits_nothing() {
    let daemon = Daemon::start().await;
    let launch = writing_launch(WORKSPACE).to_string();
    let mut server = started(&daemon, &["--tools", &launch]).await;
    let content = r#""content":{"category":"FACT","summary":"a zebrine harbor","rationale":""}"#;
    let form = format!(r#""put":{{{content}}}"#);
    let good = format!(r#""source":"memory","write_id":"a-zebrine-lamp",{form}"#);
    let takes = "`source`, `write_id` and exactly one of `put`, `correct` and `retire`";
    let unknown = format!(
        "The call holds an argument or a member in it that `memory_write` does not take; it takes {takes} alone."
    );
    let one_form = format!("The call breaks a rule of `memory_write`, which takes {takes}.");
    let either = |is: &str| {
        format!(
            "An argument or a member in it is {is}, or is one that `memory_write` does not take."
        )
    };
    let within = |is: &str| format!("The argument `put`, or a member in it, is {is}.");
    let of_put = |from: &str, to: &str| {
        let changed = good.replace(from, to);
        assert_ne!(changed, good, "{from}");
        changed
    };
    let mut refused: Vec<(String, &str)> = Vec::new();
    for own in [r#""handle":"zebrine""#, r#""deadline_ms":1"#] {
        refused.push((format!("{good},{own}"), &unknown));
        refused.push((format!("{own},{good}"), &unknown));
    }
    refused.push((format!(r#"{good},"request_id":"zebrine""#), &unknown));
    for member in [
        "workspace",
        "principal",
        "harness",
        "source_kind",
        "project",
    ] {
        refused.push((format!(r#"{good},"{member}":"zebrine""#), &unknown));
    }
    let twice = "The argument `write_id` is given twice.";
    let (missing, repeated) = (either("missing"), either("given twice"));
    let (range, kind) = (within("out of its range"), within("of the wrong type"));
    refused.extend([
        (format!(r#"{good},"write_id":"zebrine""#), twice),
        (
            of_put(r#""write_id":"a-zebrine-lamp","#, ""),
            "The argument `write_id` is missing.",
        ),
        (
            of_put("a-zebrine-lamp", ""),
            "The argument `write_id` is out of its range.",
        ),
        (of_put(&format!(",{form}"), ""), &one_form),
        (
            format!(r#"{good},"retire":{{"key":"k","revision":1}}"#),
            &one_form,
        ),
        (of_put(r#","rationale":"""#, ""), &missing),
        (
            of_put(
                r#""rationale":"""#,
                r#""rationale":"","rationale":"zebrine""#,
            ),
            &repeated,
        ),
        (
            of_put(
                r#""rationale":"""#,
                r#""rationale":"","principal":"zebrine""#,
            ),
            &unknown,
        ),
        (of_put(r#""FACT""#, r#""""#), &range),
        // One byte past the bound of the three texts, in a line past the 64 KiB of which the decoder names every member.
        (of_put("a zebrine harbor", &"v".repeat(131_069)), &range),
        (of_put(r#""FACT""#, "7"), &kind),
    ]);
    let tip = daemon.tip().await;
    for (id, (arguments, broken)) in (1..).zip(&refused) {
        let answered = result(
            &mut server,
            &call(id, "memory_write", &format!("{{{arguments}}}")),
        );
        // The answer has no request id where the line holds two.
        let line = if !arguments.contains("request_id") {
            format!(r#"{{"request_id":"call-{id}","refusal":"malformed_request"}}"#)
        } else {
            r#"{"refusal":"malformed_request"}"#.to_owned()
        };
        assert_eq!(answered, refusal(&line, broken), "call {id}");
    }
    assert_eq!(daemon.tip().await, tip, "a refused call commits nothing");
    let line = call(1, "memory_write", &format!("{{{good}}}"));
    let written = result(&mut server, &line)["structuredContent"].take();
    pair_of(&written);
    assert_eq!(daemon.tip().await, tip + 1);
    assert_eq!(server.finish().0, 0);
}

/// The sentence of a `write`'s `word`: what the word's row of the contract says of a `write` of `memory`, held to the
/// row's words. Of `written` it is the row without its part on `host_references`; of `changed` and `missing` the part on
/// a `write` of `memory`; of `denied` the row's first sentence and its part on a `write`; of `unavailable` that part, less
/// the request id, which the server gives by itself; and each of the two refusals has its row whole.
fn sentence(word: &str) -> String {
    let row = action(word);
    let between = |from: &str, until: &str| {
        let (_, part) = row.split_once(from).expect("the part's opening");
        let (part, _) = part.split_once(until).expect("the part's end");
        format!("{}{part}", from.trim_start())
    };
    match word {
        "written" => between("For `memory`, ", " For `host_references`, "),
        "changed" | "missing" => between(
            " For a `write` of `memory`: ",
            " For a `write` of `host_references`: ",
        ),
        "denied" => {
            let (first, _) = row.split_once(" Bind this gateway first").expect("the act");
            let part = between(" For a `write`: ", " For `host_records`, ");
            format!("{first} {part}")
        }
        "unavailable" => {
            let part = between(" For a `write`: ", " For `host_references` a resend ");
            let without = part.replace("each under a new request id but with", "each with");
            assert_ne!(part, without, "{row}");
            without
        }
        "write_id_reused" | "record_protected" => row.to_owned(),
        other => panic!("{other} is no word of a `write`"),
    }
}

/// Each of a `write`'s seven words through the tool: the result is the plain gateway's answer to the same write, byte for
/// byte, and the sentence of the word, and nothing more, and is no error. A launch whose Bind lists further sources
/// serves no `write` of one: each is `denied`, whatever its form and whatever a plain gateway answers, and commits nothing,
/// since the contract has a host forward no `write` of `host_references` that a tool caller wrote. The server's log names
/// each call by its word, and neither it nor a result holds a handle, and the log no text, key or `write_id`. A mode that
/// gives a `write` the sentence of a Read, or of `unavailable` for the words that a Read does not have, fails.
#[tokio::test]
async fn each_word_of_a_write_carries_the_plain_gateways_answer_and_its_sentence() {
    let mut daemon = Daemon::start().await;
    let mut launch = writing_launch(WORKSPACE);
    launch["sources"] = json!(["memory", "host_references", "host_records", "team"]);
    let mut plain = started(&daemon, &[]).await;
    let bound = plain.exchange(&json!({"bind": launch}));
    let handle = handle_of(&bound, "launch");
    assert!(holds_a_handle(&bound.to_string()));
    let mut server = Process::start(daemon.fixture.root(), &["--tools", &launch.to_string()]);
    let asked = |source: &str, write_id: &str, form: &Value| {
        let mut body = form.clone();
        body["handle"] = json!(handle);
        body["source"] = json!(source);
        body["write_id"] = json!(write_id);
        body["deadline_ms"] = json!(5000);
        json!({"write": body})
    };
    let mut calls = 0;
    let mut words = vec!["bound".to_owned()];
    let mut ask = |source: &str, write_id: &str, form: &Value, word: &str| -> Value {
        calls += 1;
        words.push(word.to_owned());
        let behind = [sentence(word)];
        let line = if source == "memory" {
            let asked = asked(source, write_id, form);
            compared(&mut plain, &mut server, calls, asked, &behind)
        } else {
            // What a plain gateway answers of another source is a later build's to change, and the tool's is not.
            let mut arguments = arguments(write_id, form);
            arguments["source"] = json!(source);
            let line = format!(r#"{{"request_id":"call-{calls}","outcome":"denied"}}"#);
            let sent = call(calls, "memory_write", &arguments.to_string());
            assert_eq!(result(&mut server, &sent), answered(&line, &behind));
            line
        };
        assert!(!holds_a_handle(&line), "{line}");
        let answer: Value = serde_json::from_str(&line).expect("an answer");
        let said = answer.get("outcome").or(answer.get("refusal"));
        assert_eq!(said, Some(&json!(word)), "{line}");
        answer
    };
    let first = pair_of(&ask("memory", "a-lamp", &put("a velvet harbor"), "written"));
    let second = correct(&first, "a velvet quay");
    let second = pair_of(&ask("memory", "a-stool", &second, "written"));
    ask(
        "memory",
        "a-lamp",
        &put("a woollen harbor"),
        "write_id_reused",
    );
    ask("memory", "a-shelf", &retire(&first), "changed");
    let unwritten = ("a-key-of-nobody".to_owned(), 7);
    ask("memory", "a-shelf", &retire(&unwritten), "missing");
    protect(&daemon, &object_of(&daemon, "a velvet quay"));
    ask("memory", "a-shelf", &retire(&second), "record_protected");
    let tip = daemon.tip().await;
    let refer = json!({"refer": {"key": "k", "revision": 1, "order": 1, "fields": []}});
    for source in ["host_references", "host_records", "team", "other"] {
        for form in [&put("a velvet kite"), &retire(&second), &refer] {
            ask(source, "a-shelf", form, "denied");
        }
    }
    ask("memory", "a-shelf", &refer, "denied");
    assert_eq!(daemon.tip().await, tip, "a denied write commits nothing");
    daemon.fixture.kill();
    ask("memory", "a-shelf", &put("a velvet kite"), "unavailable");

    let (_, left, log) = server.finish();
    assert!(left.is_empty(), "{left:?}");
    assert_eq!(outcomes(&log), words, "{log}");
    assert!(!holds_a_handle(&log), "{log}");
    for held in ["velvet", "woollen", "copper", "a-lamp", "a-shelf", &first.0] {
        assert!(!log.contains(held), "{held} stands in {log}");
    }
    plain.finish();
}
