//! The tool mode's third tool, `memory_write`, as a process over the fixture daemon: where it is offered, what a call of
//! it writes under the launch's binding, what a call cannot name, and what each word of an answer says to do next.

use std::collections::HashSet;
use std::path::Path;

use portable_contract::Request;
use portable_gateway::{RecordErase, SeedStanding};
use serde_json::{Value, json};

use super::own::{note, state};
use super::process::started;
use super::read::supersede;
use super::support::gateway_process::{GatewayProcess, answer_in, handle_of};
use super::tools::{
    action, call, compared, find_call, holds_a_handle, notes, outcomes, read_call, refused_for,
    request, result, writing_launch,
};
use super::write_effects::{WORKSPACE, correct, line, object_of, pair_of, protect, put, retire};
use super::write_effects::{named, next, writing};
use super::{ALPHA_ROOT, Daemon};

/// The arguments of the write `write_id` of `form`.
fn arguments(write_id: &str, form: &Value) -> Value {
    let mut arguments = json!({"source": "memory", "write_id": write_id});
    let form = form.as_object().expect("a form").clone();
    arguments.as_object_mut().expect("an object").extend(form);
    arguments
}

pub(super) fn write_call(id: u64, write_id: &str, form: &Value) -> String {
    call(id, "memory_write", &arguments(write_id, form).to_string())
}

/// The contract's answer in the result of the call `line`, less its request id. The result holds no handle.
pub(super) fn answer(server: &mut GatewayProcess, line: &str) -> Value {
    let result = result(server, line);
    assert!(
        !holds_a_handle(&result.to_string()),
        "a result with a handle"
    );
    let mut answer = answer_in(&result);
    let members = answer.as_object_mut().expect("an answer");
    assert!(
        members
            .remove("request_id")
            .is_some_and(|id| id.is_string())
    );
    answer
}

/// The tool is listed and called only under a launch whose binding takes a `write` of `memory`: under one that does not
/// list the word, one that offers version 1 alone and one that does not list the source, the list holds two tools and a
/// call is one of an unknown tool, which reaches no decoder. Rejects a mode that goes by the word in the launch or by the
/// build's capability, which each of the launches is given, and one that lists the tool and calls it by two rules.
#[tokio::test]
async fn the_tool_is_offered_only_where_the_launchs_binding_takes_a_write() {
    let daemon = Daemon::start().await;
    let form = put("a velvet harbor");
    for (write_id, change, tools) in [
        ("a-lamp", json!({}), 3),
        (
            "a-stool",
            json!({"versions": [2], "operations": ["write"]}),
            3,
        ),
        ("a-shelf", json!({"operations": ["find", "read"]}), 2),
        ("a-chair", json!({"versions": [1]}), 2),
        ("a-bench", json!({"sources": ["team", "host_records"]}), 2),
    ] {
        let mut bind: Value = serde_json::from_str(&writing_launch(WORKSPACE)).unwrap();
        let change = change.as_object().unwrap().clone();
        bind.as_object_mut().unwrap().extend(change);
        let mut server = started(&daemon, &["--tools", &bind.to_string()]).await;
        let listed = result(
            &mut server,
            &request(1, "tools/list", json!({})).to_string(),
        );
        assert_eq!(
            listed["tools"].as_array().map(Vec::len),
            Some(tools),
            "{bind}"
        );
        server.send(write_call(2, write_id, &form).as_bytes());
        let reply = server.answer();
        let answered = if tools == 3 {
            assert_eq!(answer_in(&reply["result"])["outcome"], "written");
            &["bound", "written"][..]
        } else {
            let error = json!({"code": -32602, "message": "Unknown tool"});
            assert_eq!(reply["error"], error, "{bind}");
            &["bound"]
        };
        let (status, _, log) = server.finish();
        assert_eq!(
            (status, outcomes(&log)),
            (0, Vec::from_iter(answered.iter().map(|it| it.to_string())))
        );
    }
}

/// A call records, corrects and retires in the workspace that the launch bound, under its principal, by the pairs that Find
/// and Read return, also behind a correction that a plugin made last. A pair that is no longer the record's answers
/// `changed` with the current one. A call sent again under its `write_id` answers as the first did and commits nothing. The
/// category is a text of the caller's own. The log holds the words alone, and no result a handle. Rejects a mode that hands
/// the pair on in another form, that makes a `write_id` of its own for each call, and one that logs what a call holds.
#[tokio::test]
async fn a_call_records_corrects_and_retires_by_the_pairs_that_find_and_read_return() {
    let daemon = Daemon::start().await;
    let mut server = started(&daemon, &["--tools", &writing_launch(WORKSPACE)]).await;
    let found = |server: &mut GatewayProcess| {
        let found = answer(server, &find_call(9, "velvet"));
        let results = found["results"].as_array().expect("results").clone();
        assert!(results.len() < 2, "{found}");
        let pair = |it: &Value| {
            (
                it["key"].as_str().unwrap().to_owned(),
                it["revision"].as_u64().unwrap(),
            )
        };
        results.first().map(pair)
    };
    let mut first = put("a velvet harbor");
    first["put"]["content"]["category"] = json!("a word of no list");
    let recorded = write_call(1, "a-lamp", &first);
    let written = answer(&mut server, &recorded);
    let pair = pair_of(&written);
    assert_eq!(pair.1, 1);
    let tip = daemon.tip().await;
    assert_eq!(answer(&mut server, &recorded), written);
    assert_eq!(daemon.tip().await, tip, "a call sent again commits nothing");
    assert_eq!(found(&mut server), Some(pair.clone()));
    let read = answer(&mut server, &read_call(2, &json!(pair.0), pair.1));
    assert_eq!(read["content"], first["put"]["content"], "{read}");
    assert_eq!(read["provenance"]["author"], "p-1", "{read}");
    assert_eq!(read["provenance"]["source_kind"], "assistant", "{read}");
    assert_eq!(read["provenance"]["lineage"], "eidnara_memory", "{read}");
    assert_eq!(read["provenance"]["label"], "inferred", "{read}");

    let corrected = answer(
        &mut server,
        &write_call(3, "a-stool", &correct(&pair, "a velvet quay")),
    );
    let second = next(&pair);
    assert_eq!(corrected, named("written", &second));
    let tip = daemon.tip().await;
    for (write_id, form) in [
        ("a-shelf", correct(&pair, "a velvet pier")),
        ("a-chair", retire(&pair)),
    ] {
        let stale = answer(&mut server, &write_call(4, write_id, &form));
        assert_eq!(stale, named("changed", &second));
    }
    assert_eq!(daemon.tip().await, tip, "a stale pair commits nothing");

    let object = object_of(&daemon, "a velvet quay");
    let revised = vec![supersede(&object, "mem-revised", "a velvet mole", 3)];
    daemon
        .commit(Path::new(ALPHA_ROOT), "revised", revised)
        .await;
    let third = found(&mut server).expect("the revised record");
    assert_eq!(third, next(&second));
    let read = answer(&mut server, &read_call(5, &json!(third.0), third.1));
    assert_eq!(read["content"]["summary"], "a velvet mole", "{read}");
    let fourth = answer(
        &mut server,
        &write_call(6, "a-bench", &correct(&third, "a velvet dock")),
    );
    let fourth = pair_of(&fourth);
    assert_eq!(fourth, next(&third));
    let retired = answer(&mut server, &write_call(7, "a-table", &retire(&fourth)));
    assert_eq!(retired, named("written", &fourth));
    assert_eq!(found(&mut server), None);

    let (status, _, log) = server.finish();
    assert_eq!(status, 0, "{log}");
    let of_a_call = ["duration_us", "event", "outcome", "request_id", "wait_us"];
    let mut notes = notes(&log);
    for note in &notes[1..notes.len() - 1] {
        let mut members: Vec<&String> = note.as_object().unwrap().keys().collect();
        members.sort();
        assert_eq!(members, of_a_call, "{note}");
    }
    // The launch's line names the data root, whose path is the test's own and can hold a short name of the list.
    let root = std::fs::canonicalize(daemon.fixture.root()).expect("the root's real path");
    let named = notes[0].as_object_mut().unwrap().remove("data_root");
    assert_eq!(named, Some(json!(root)));
    let log = json!(notes).to_string();
    for held in [
        "velvet", "copper", "no list", "a-lamp", "a-shelf", &pair.0, WORKSPACE, "p-1",
    ] {
        assert!(!log.contains(held), "{held} stands in {log}");
    }
    assert!(!holds_a_handle(&log));
}

/// Two calls with one text whose `write_id`s differ in the case of one letter, or in a space at the end, are two writes: each
/// answers `written` with a key of its own, and each sent again answers its own key and commits nothing. Rejects a mode that
/// trims a `write_id` or folds its case, under which the later call answers the earlier one's key.
#[tokio::test]
async fn write_ids_that_differ_in_a_letters_case_or_a_space_are_two_writes() {
    let daemon = Daemon::start().await;
    let mut server = started(&daemon, &["--tools", &writing_launch(WORKSPACE)]).await;
    let form = put("a velvet harbor");
    let calls = ["a-lamp", "a-Lamp", "a-stool", "a-stool "].map(|id| write_call(1, id, &form));
    let first = calls.each_ref().map(|call| answer(&mut server, call));
    let keys: HashSet<String> = first.iter().map(|written| pair_of(written).0).collect();
    assert_eq!(keys.len(), calls.len(), "{first:?}");
    let tip = daemon.tip().await;
    let again = calls.each_ref().map(|call| answer(&mut server, call));
    assert_eq!(again, first);
    assert_eq!(daemon.tip().await, tip, "a call sent again commits nothing");
    assert_eq!(server.finish().0, 0);
}

/// The schema of each form lists, and requires, the members of the form that the tests here send and that the gateway takes,
/// each of the type that is sent.
#[tokio::test]
async fn the_schema_of_each_form_is_the_contracts() {
    let daemon = Daemon::start().await;
    let mut server = started(&daemon, &["--tools", &writing_launch(WORKSPACE)]).await;
    let ask = request(1, "tools/list", json!({})).to_string();
    let schema = result(&mut server, &ask)["tools"][2]["inputSchema"].take();
    let pair = ("k-1".to_owned(), 1);
    let mut sent = arguments("a-lamp", &put("a velvet harbor"));
    let members = |object: &Value| {
        let mut names: Vec<String> = object.as_object().unwrap().keys().cloned().collect();
        names.sort();
        names
    };
    let typed = |properties: &Value, sent: &Value| {
        for (name, value) in sent.as_object().unwrap() {
            let is = match value {
                Value::String(_) => "string",
                Value::Number(_) => "integer",
                _ => "object",
            };
            assert_eq!(properties[name]["type"], is, "{name}");
        }
    };
    let closed = |schema: &Value, sent: &Value| {
        assert_eq!(schema["type"], "object", "{schema}");
        typed(&schema["properties"], sent);
        let mut required: Vec<String> = serde_json::from_value(schema["required"].clone()).unwrap();
        required.sort();
        assert_eq!(required, members(sent), "{schema}");
        assert_eq!(members(&schema["properties"]), required, "{schema}");
        assert_eq!(schema["additionalProperties"], false, "{schema}");
    };
    let properties = &schema["properties"];
    for (name, form) in [
        ("put", put("a velvet harbor")),
        ("correct", correct(&pair, "a velvet harbor")),
        ("retire", retire(&pair)),
    ] {
        closed(&properties[name], &form[name]);
        if name != "retire" {
            let content = &properties[name]["properties"]["content"];
            closed(content, &form[name]["content"]);
        }
        sent[name] = json!({});
    }
    assert_eq!(members(properties), members(&sent));
    typed(properties, &sent);
    assert_eq!(schema["required"], json!(["source", "write_id"]));
    assert_eq!(server.finish().0, 0);
}

/// A `put` whose answer the caller never read, and whose record the operator has erased since, is sent again: the caller is
/// told `write_id_reused` and to send this same write no more, and the store holds no record of it. The
/// Find ahead of the erase is the control that it held one. Rejects a mode that says of this answer that a write still
/// wanted goes under a fresh id, which would store the erased text anew, and one whose repeat stores it.
#[tokio::test]
async fn a_write_whose_record_was_erased_is_told_to_send_its_text_no_more() {
    let daemon = Daemon::start().await;
    let mut server = started(&daemon, &["--tools", &writing_launch(WORKSPACE)]).await;
    let form = put("a velvet harbor");
    let (key, _) = pair_of(&answer(&mut server, &write_call(1, "a-harbor", &form)));
    let found = |server: &mut GatewayProcess, id: u64| {
        let found = answer(server, &find_call(id, "velvet"));
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        found["results"].as_array().expect("results").len()
    };
    assert_eq!(found(&mut server, 2), 1);
    let erase = RecordErase {
        workspace: WORKSPACE.to_owned(),
        directory: None,
        key,
        operator: "an operator".to_owned(),
        principal: None,
    };
    erase.send(&daemon.config()).await.expect("the erase");
    let tip = daemon.tip().await;
    let again = result(&mut server, &write_call(3, "a-harbor", &form));
    assert_eq!(answer_in(&again)["refusal"], "write_id_reused", "{again}");
    assert_eq!(again["content"][1]["text"], sentence("write_id_reused"));
    assert_eq!(daemon.tip().await, tip, "the repeat committed nothing");
    assert_eq!(found(&mut server, 4), 0);
    assert_eq!(server.finish().0, 0);
}

/// A caller names no authority and no second binding, gives no member twice, and sends one form of the three: each other call
/// is `malformed_request`, as an error of the result, with the rule in its sentence and in the log, and commits nothing. The
/// call beside them, with none of that, is written. A member that the tool does not take is told also that a `put` of the
/// tool records nothing for one user alone, and no other refused call is. Rejects a mode in which the caller's `handle`,
/// `request_id` or `write_id` wins or is dropped, one that hands a `refer` on, which the tool does not define, one that
/// tells a call of two forms that a value is out of its range, one that says of one user's writes at no refusal or at
/// each, and one that logs the text of a call that it refuses.
#[tokio::test]
async fn a_call_that_names_an_authority_or_no_one_form_is_refused_and_writes_nothing() {
    let daemon = Daemon::start().await;
    let mut server = started(&daemon, &["--tools", &writing_launch(WORKSPACE)]).await;
    let takes = "it takes `source`, `write_id` and exactly one of `put`, `correct` and `retire`.";
    let unknown = format!(
        "The call holds an argument or a member of one that `memory_write` does not take; {takes} A `put` of this tool \
         records nothing for one user alone."
    );
    let no_form = "The call holds no form or more than one; `memory_write` takes `source`, `write_id` and exactly one of \
                   `put`, `correct` and `retire`.";
    let or_else = |is: &str| {
        format!(
            "An argument or a member of one is {is}, or is one that `memory_write` does not take."
        )
    };
    let content = r#"{"category":"FACT","summary":"zebrine","rationale":""}"#;
    let good = format!(r#""source":"memory","write_id":"a-lamp","put":{{"content":{content}}}"#);
    let with = |member: &str| format!("{{{good},{member}}}");
    let instead = |from: &str, to: &str| {
        let changed = good.replace(from, to);
        assert_ne!(changed, good);
        format!("{{{changed}}}")
    };
    let form = format!(r#","put":{{"content":{content}}}"#);
    #[rustfmt::skip]
    let refused = [
        (with(r#""handle":"zebrine""#), "repeated_member", unknown.clone()),
        (with(r#""request_id":"zebrine""#), "repeated_member", unknown.clone()),
        (with(r#""deadline_ms":1"#), "repeated_member", unknown.clone()),
        (with(r#""write_id":"zebrine""#), "repeated_member", "The argument `write_id` is given twice.".to_owned()),
        (with(&format!(r#""put":{{"content":{content}}}"#)), "repeated_member", "The argument `put` is given twice.".to_owned()),
        (with(r#""workspace":"zebrine""#), "unknown_member", unknown.clone()),
        (with(r#""principal":"zebrine""#), "unknown_member", unknown.clone()),
        (with(r#""refer":{"key":"k","revision":1,"order":1,"fields":[]}"#), "not_served", unknown.clone()),
        (with(r#""refer":1,"request_id":"zebrine""#), "not_served", unknown.clone()),
        (with(r#""refer":null"#), "wrong_type", unknown.clone()),
        (with(r#""retire":null"#), "wrong_type", "The argument `retire` or a member of it is of the wrong type.".to_owned()),
        (instead(&form, r#","ref\u0065r" : {"key":"zebrine","revision":1,"order":1,"fields":[]}"#), "not_served", unknown.clone()),
        (instead(&form, r#","refer":{"key":"zebrine","revision":1,"order":1,"fields":[]}"#), "not_served", unknown.clone()),
        (instead(r#""rationale":"""#, r#""rationale":"","author":"zebrine""#), "unknown_member", unknown.clone()),
        (with(r#""retire":{"key":"k","revision":1}"#), "out_of_range", no_form.to_owned()),
        (instead(&format!(r#""memory","write_id":"a-lamp"{form}"#), r#""zebrine","write_id":"a-lamp""#), "out_of_range", no_form.to_owned()),
        (instead(r#""write_id":"a-lamp","#, ""), "missing_member", "The argument `write_id` is missing.".to_owned()),
        (instead(r#","rationale":"""#, ""), "missing_member", or_else("missing")),
        (instead(r#""FACT""#, r#"" ""#), "out_of_range", "The argument `put` or a member of it is out of its range.".to_owned()),
        (instead(&form, r#","correct":{"key":"zebrine","revision":"1","content":{}}"#), "wrong_type", "The argument `correct` or a member of it is of the wrong type.".to_owned()),
        (instead(r#""zebrine","rationale":"""#, &format!(r#""{}""#, "zebrine".repeat(10_000))), "missing_member", or_else("missing")),
        (with(r#""refer":1,"candidates":1,"candidates":2"#), "not_served", unknown),
        (instead(r#""a-lamp""#, "7"), "wrong_type", "The argument `write_id` is of the wrong type.".to_owned()),
    ];
    let commits = daemon.tip().await;
    for (arguments, _, broken) in &refused {
        assert!(arguments.contains("zebrine"), "{arguments}");
        let refused = result(&mut server, &call(1, "memory_write", arguments));
        let answer = answer_in(&refused);
        assert_eq!(answer["refusal"], "malformed_request", "{arguments}");
        // Two request ids stand on the line where the caller gives one.
        let has_id = answer.get("request_id").is_some();
        assert_eq!(has_id, !arguments.contains("request_id"), "{arguments}");
        assert_eq!(refused["isError"], true, "{arguments}");
        assert_eq!(
            refused["content"][1]["text"],
            refused_for(broken),
            "{arguments}"
        );
        assert!(!refused.to_string().contains("zebrine"), "{refused}");
    }
    assert_eq!(
        daemon.tip().await,
        commits,
        "a refused call commits nothing"
    );
    let written = answer(
        &mut server,
        &call(2, "memory_write", &format!("{{{good}}}")),
    );
    pair_of(&written);
    let log = server.finish().2;
    assert!(!log.contains("zebrine"), "a call's text stands in {log}");
    let faults: Vec<Value> = notes(&log)
        .iter()
        .filter(|note| note["outcome"] == "malformed_request")
        .map(|note| note["fault"]["what"].clone())
        .collect();
    let rules: Vec<&str> = refused.iter().map(|(_, rule, _)| *rule).collect();
    assert_eq!(faults, rules);
}

/// What the mode says behind the contract's row of `record_protected`: the cause, as a rule, and the ways that are open.
const PROTECTED: &str = "Nothing was written. As a rule such a record rests on the user's own statement or approval, or was \
    captured from a session, and this tool then neither corrects nor retires it. Tell the user so. Where this server's \
    launch maps the user's project, two ways are open in a Pi or OpenCode session of it, one that names this launch's \
    `principal` where the record's `scope` is `principal`: state the new rule as a plain sentence, which normally replaces \
    the old one while memory capture is on (a session that names a person keeps it for that person alone, and a \
    rule of the workspace then stands for everybody else), or mark the old one stale. A `put` of the new fact is found by search and \
    does not take the rule's place.";

/// What it says behind the row of `write_id_reused`: what became of this call, and when a new `write_id` is right.
const REUSED: &str = "This call wrote nothing. Send it under a fresh `write_id` only where another write holds this one \
    and no try of this write was written or is open; repeat an open try under its own. Where this same write may hold it, \
    send it no more: it may have taken effect, and its text may have been erased since.";

/// The sentence of `word`: what its row of the contract's table says of a `write` of `memory`, of `denied` behind the row's
/// first sentence, less what it says of a reference and of an `end` and with what is still owed in the caller's terms, and
/// of `unavailable` less the new request id, which the mode makes for each call. [`PROTECTED`] stands behind the row of
/// `record_protected`, and [`REUSED`] behind that of `write_id_reused`.
pub(super) fn sentence(word: &str) -> String {
    let row = action(word);
    let (from, to) = match word {
        "changed" | "missing" => (
            "For a `write` of `memory`: ",
            " For a `write` of `host_references`: ",
        ),
        "denied" => ("For a `write`: ", " For `host_records`, "),
        "unavailable" => ("For a `write`: ", " For `host_references` a resend "),
        "written" => ("For `memory`, ", " For `host_references`, "),
        "record_protected" => return format!("{row} {PROTECTED}"),
        "write_id_reused" => return format!("{row} {REUSED} {OF_A_SPENT_ID}"),
        _ => return row.to_owned(),
    };
    let start = row.find(from).expect("what the row says of a `write`");
    let (kept, _) = row[start..].split_once(to).expect("what it says next");
    match word {
        "denied" => {
            let opening = "Do not resend; the binding does not allow the request. ";
            assert!(row.starts_with(opening), "{row}");
            let (cause, rest) = kept
                .split_once(" For a `write`, a Find or a Read of `host_references`")
                .expect("what a build without the source answers");
            let (_, again) = rest.split_once(" Where the same write").expect("its end");
            let of_a_host = [
                (
                    " or was made while memory was off, the host has ended the source, the binding's workspace is archived, or the \
                     `refer` is one that the section on references has the provider refuse;",
                    ", was made while memory was off, or its workspace is archived;",
                ),
                (
                    "neither lifts an archive nor has the provider take such a `refer`.",
                    "does not lift an archive.",
                ),
                (
                    "this row's first words, the last `refer`, `correct` or `retire` of a key that the host still wants",
                    "these first words, the last `correct` or `retire` of a key that is still wanted",
                ),
                (
                    "of this contract names that cause or tells that it has ended, so the host sends it again, under a new request id \
                     and with the same `write_id`, form, pair and content, order or fields, on a later binding",
                    "names that cause or tells that it has ended, so tell the person, and send it again with the same `write_id`, \
                     form, pair and content, on a binding",
                ),
                (
                    "when it learns of the end in another way or at times of its own choosing.",
                    "once the workspace is restored or, where memory was off, once memory is on and this server is launched anew.",
                ),
            ];
            let cause = of_a_host
                .iter()
                .fold(cause.to_owned(), |cause, (row, tool)| {
                    assert!(cause.contains(row), "{cause}");
                    cause.replace(row, tool)
                });
            format!("{opening}{cause} Where the same write{again}")
        }
        "unavailable" => {
            let without = kept.replace("each under a new request id but with", "each with");
            let without =
                without.replace("pair, content, `order` and `fields`,", "pair and content,");
            assert_ne!(kept, without);
            without
        }
        _ => kept.to_owned(),
    }
}

/// What the mode says behind the row of `write_id_reused`, which a call sent again from another project is answered too.
const OF_A_SPENT_ID: &str = "What it wrote may \
     stand in another project than this server reads, as where the launch's directory has come to belong to another \
     one since: do not say that it is recorded here unless `memory_find` names it. If you meant a second record in this \
     project, know that the text of the first was not erased and have no open try of it, send it under a fresh `write_id`.";

/// What the mode says behind the row's sentence of a `put` that was `written`: for whom the record is, which no answer names.
const OF_A_PUT: &str = "What this `put` recorded is for every user of the workspace; a `put` of this tool records nothing for one user alone.";

/// What it says there of a `correct` and a `retire`, whose record's scope the mode does not know.
const OF_A_CHANGE: &str =
    "Where the record's `scope` is `workspace`, the change holds for every user of the workspace.";

/// Each of the eight words of a `write`: the result holds the line that a plain gateway answers to the same `write`, byte
/// for byte, the word's own sentence, and nothing else but `isError`, which stands for `malformed_request` alone,
/// as [`compared`] has it. The pair of `record_protected` is of a record that stands on the user's own statement, for a
/// `correct` and a `retire`. Behind the sentence of `written` stands [`OF_A_PUT`] for a `put`, also for one sent again,
/// and [`OF_A_CHANGE`] for a `correct` and a `retire`; no other word has a sentence more. A `correct` of a record that is
/// the principal's own is written for that principal alone, and is told [`OF_A_CHANGE`] as each `correct` is. The last
/// call finds the daemon lost: what it says of the server's end stands ahead of its sentence, which still asks for the
/// same `write_id`. Rejects a mode that gives a word the sentence of a Read, also there, that of `unavailable` or none,
/// one that tells a `correct` or a `retire` what a `put` is told or nothing, one that tells a `put` so at its first send
/// alone, and one that says of the tool what holds of its `put` alone.
#[tokio::test]
async fn each_word_of_a_write_carries_the_plain_gateways_answer_and_its_rows_sentence() {
    let mut daemon = Daemon::start().await;
    let bind = json!(Request::Bind(writing(WORKSPACE, "p-1", "s-1")));
    let mut plain = started(&daemon, &[]).await;
    let handle = handle_of(&plain.exchange(&bind), "b-1");
    let written = |plain: &mut GatewayProcess, write_id: &str, summary: &str| {
        pair_of(&plain.exchange(&line("w-1", &handle, write_id, put(summary))))
    };
    let kept = written(&mut plain, "a-lamp", "a velvet harbor");
    let current = pair_of(&plain.exchange(&line(
        "w-2",
        &handle,
        "a-stool",
        correct(&kept, "a velvet quay"),
    )));
    let stated = written(&mut plain, "a-shelf", "a paper lantern");
    protect(&daemon, &object_of(&daemon, "a paper lantern"));
    let hers = note("a-note", "a tin whistle", "p-1");
    let hers = state(&daemon, "p-1", &hers, SeedStanding::Own).await;
    let hers = (hers.expect("her own note is written").object_id, 1);
    let mut server = GatewayProcess::start(
        daemon.fixture.root(),
        &["--tools", &writing_launch(WORKSPACE)],
    );
    let ask = |write_id: &str, form: Value| line("w-1", &handle, write_id, form);
    let mut elsewhere = ask("a-kite", put("a woollen kite"));
    elsewhere["write"]["source"] = json!("team");
    let mut nameless = ask("a-kite", put("a woollen kite"));
    nameless["write"]
        .as_object_mut()
        .unwrap()
        .remove("write_id");
    let unwritten = ("unwritten".to_owned(), 1);
    #[rustfmt::skip]
    let asks = [
        ("written", ask("a-bench", put("a woollen kite"))),
        ("written", ask("a-table", correct(&current, "a velvet pier"))),
        ("changed", ask("a-chair", correct(&kept, "a velvet dock"))),
        ("missing", ask("a-chair", retire(&unwritten))),
        ("denied", elsewhere),
        ("write_id_reused", ask("a-lamp", put("another harbor"))),
        ("record_protected", ask("a-chair", correct(&stated, "a paper kite"))),
        ("record_protected", ask("a-chair", retire(&stated))),
        ("malformed_request", nameless),
        ("written", ask("a-table-gone", retire(&next(&current)))),
        ("written", ask("a-bench", put("a woollen kite"))),
        ("written", ask("a-note", correct(&hers, "a tin flute"))),
        ("unavailable", ask("a-chair", put("a paper boat"))),
    ];
    let ends = "This server's daemon is lost, and the server has ended with this answer; the tools answer again once a \
        daemon runs and the harness has started the server anew, which some harnesses do at the next call.";
    let mut words: Vec<&str> = asks.iter().map(|(word, _)| *word).collect();
    for (id, (word, asked)) in (1..).zip(asks) {
        if word == "unavailable" {
            // The row ahead wrote the next revision of her own record, which is hers alone as the first was.
            let read = super::support::gateway_process::read("r-1", &handle, &hers.0, 2);
            let own = plain.exchange(&read);
            assert_eq!(own["provenance"]["scope"], "principal", "{own}");
            daemon.fixture.kill();
        }
        let says = if word == "malformed_request" {
            refused_for("The argument `write_id` is missing.")
        } else if word == "unavailable" {
            format!("{ends} {}", sentence(word))
        } else {
            sentence(word)
        };
        let says = match asked["write"].get("put") {
            _ if word != "written" => says,
            Some(_) => format!("{says} {OF_A_PUT}"),
            None => format!("{says} {OF_A_CHANGE}"),
        };
        let line = compared(&mut plain, &mut server, id, asked, &[says]);
        assert!(line.contains(&format!(r#""{word}""#)), "{word}: {line}");
    }
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), 8, "{words:?}");
    let status = server.wait_for_exit("the server waited for input behind the loss");
    assert_eq!(status.code(), Some(1));
    assert_eq!(server.finish().1, Vec::<String>::new());
}
