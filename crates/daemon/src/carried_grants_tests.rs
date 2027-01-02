//! What a memory server showed of another workspace goes with its grant: the session's summaries, its search, its stored
//! prompt with the hints and the list of tasks in it, and what the summarizer is given. Each planted text is made-up.

use super::transient_repeat_tests::{MINE, Stage, request, rows_of};
use super::transient_tests::{listed, settled};
use super::*;
use memory_store::carried_grants::{CarriedGrant, WITHHELD_TITLE};

const AHEAD: &str = "the almanac opens at the spring tide";
const HERS: &str = "now write the report for the harbor office";
const FOUND: &str = "the ferry leaves the east quay at dawn";
const RETOLD: &str = "boats start from the eastern pier once it is light";
const LISTED: &str = "ask the board about the eastern pier";
/// What the summarizer makes of the part ahead of the server's first answer, and of the part behind it.
const SUM_AHEAD: &str = "They opened the almanac.";
const SUM_CARRIED: &str = "The eastern boats start at first light.";
const SUM_LATER: &str = "The report names the western pier.";

const SERVER: u16 = 9;

/// The route of a memory server that serves `workspace` by a grant to one person.
fn server(workspace: &str) -> SessionBinding {
    let session = portable_gateway::internal_session(workspace, "tovik", "tools-1");
    let mut bound = binding_with_harness(&format!("/made-up/{workspace}"), "cli", &session);
    bound.principal = Some("tovik".to_owned());
    bound
}

fn mark_of(served: &SessionBinding) -> String {
    carried_grants::mark_of(served).unwrap()
}

/// What the server answers, as the harness holds it in a tool's result.
fn answer(mark: &str) -> String {
    format!(r#"{{"request_id":"call-1-{mark}","results":[{{"text":"{FOUND}"}}]}}"#)
}

/// The turn of a session in which the server answers once. The person types on both sides of the answer.
fn turn(mark: &str) -> Value {
    let todos = json!([{ "id": "1", "content": LISTED, "status": "pending", "priority": "high" }]);
    json!([
        { "types": "open the almanac" },
        { "says": AHEAD },
        { "types": "what did the harbor team decide?" },
        { "call": ["find", { "query": "ferry" }, answer(mark)] },
        { "says": RETOLD, "call": ["todowrite", { "todos": todos }, "[]"] },
        { "types": HERS },
        { "says": "Written." },
    ])
}

/// A pass over `rows` with `exchanges` later ones behind them. With `summed` the window is full, and the summary that is made
/// behind the pass holds that. Without it the pass has no reason of its own to make the prompt anew.
async fn pass(stage: &Stage, rows: &[Value], exchanges: u64, summed: &'static str) -> String {
    let state = Arc::clone(&stage.producer);
    *stage.producer.on_await_output.lock().unwrap() = Some(Box::new(move || {
        for output in state.outputs.lock().unwrap().iter_mut() {
            for tier in ["p1", "p2", "p3"] {
                let end = format!("</{tier}>");
                *output = output.replace(&end, &format!(" {summed}{end}"));
            }
        }
    }));
    let tokens = if summed.is_empty() { 1_000 } else { 48_000 };
    let mut request = request(stage.harness, rows, exchanges, tokens);
    request["todo_tool_present"] = json!(true);
    let served = source_capture_tests::pass(&stage.handler, request).await;
    if let Some(run) = (stage.handler).live_history_summarizer_completion_wait(MINE) {
        tokio::time::timeout(TEST_WAIT_BUDGET, run).await.unwrap();
    }
    settled(&stage.handler).await;
    served.to_string()
}

/// A session of `harness` that has gone through `turn`, with a summary for each of `summed`, and what its last pass served.
async fn played(
    harness: &'static str,
    servers: &[SessionBinding],
    turn: &Value,
    summed: &[&'static str],
) -> (Stage, Vec<Value>, String) {
    let stage = Stage::under(harness, listed(&[])).await;
    for (number, served) in servers.iter().enumerate() {
        let route = test_route(SERVER + number as u16);
        stage.handler.bind_route(route, served.clone());
    }
    let (rows, windows) = rows_of(harness, turn);
    for window in windows {
        pass(&stage, &rows[..window], 0, "").await;
    }
    for (number, summed) in summed.iter().enumerate() {
        pass(&stage, &rows, 40 + number as u64, summed).await;
    }
    let served = pass(&stage, &rows, 45, "").await;
    (stage, rows, served)
}

/// What the session's own search answers.
async fn searched(stage: &Stage, query: &str) -> String {
    let search =
        json!({ "name": "eidnara_search", "arguments": { "query": query, "match": "words" } });
    tool_body(stage.handler.dispatch_value(test_route(7), search).await).to_string()
}

/// A summary ends ahead of the call that brings the server's first answer, and the next one begins with it. While the server
/// runs, the prompt, the search and the summarizer hold all of it. Behind its end, be that the route's close, another
/// workspace in its place or a new process of the daemon, the prompt, the search and each request to the summarizer hold what
/// the person typed and what stood ahead, and nothing that the agent said, wrote into its list or was summed up to have said.
/// A server of the same workspace that runs again gives it back, and a session of the harness in that workspace does not.
/// Today's build keeps all of it behind each end. A view that goes by the whole session loses what stood ahead, a prompt
/// that is made anew for no grant keeps the text until the next fold, one that drops a summary loses what she typed, and one
/// that is made at the fold, or that changes the stored row, gives nothing back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_memory_server_showed_goes_and_comes_with_its_grant() {
    let served = server("harbor");
    let holds = |text: &str, held: [&str; 2], gone: [&str; 2], case: &str| {
        for one in held {
            assert!(text.contains(one), "{case}: {one}: {text}");
        }
        for one in gone {
            assert!(!text.contains(one), "{case}: {one}: {text}");
        }
    };
    for harness in ["pi", "opencode"] {
        for end in ["a close", "another workspace", "a new process"] {
            let case = format!("{harness}, {end}");
            let summed = [SUM_AHEAD, SUM_CARRIED, SUM_LATER];
            let servers = std::slice::from_ref(&served);
            let (mut stage, rows, now) =
                played(harness, servers, &turn(&mark_of(&served)), &summed).await;
            let stored = stage.store.load_history_segments(MINE).unwrap();
            let ranges = stored
                .iter()
                .map(|row| (row.start_message, row.end_message));
            let ranges: Vec<_> = ranges.take(2).collect();
            assert_eq!((ranges[0], ranges[1].0), ((1, 3), 4), "{case}");
            for text in [SUM_AHEAD, SUM_CARRIED, LISTED] {
                assert!(now.contains(text), "{case}: {text}: {now}");
            }
            assert!(
                searched(&stage, "eastern boats")
                    .await
                    .contains(SUM_CARRIED)
            );
            let prompts = std::mem::take(&mut *stage.producer.prompts.lock().unwrap()).concat();
            for text in [RETOLD, SUM_CARRIED, HERS] {
                assert!(prompts.contains(text), "{case}: {text}");
            }

            match end {
                "a close" => stage.handler.unbind_route(test_route(SERVER)),
                "another workspace" => {
                    (stage.handler).bind_route(test_route(SERVER), server("elsewhere"));
                }
                _ => stage = stage.restarted().await,
            }
            // Her own session in the workspace is no server of it.
            let mut hers = binding_with_harness("/made-up/harbor", harness, "hers");
            hers.principal = served.principal.clone();
            stage.handler.bind_route(test_route(SERVER + 1), hers);
            assert!(
                !searched(&stage, "eastern boats").await.contains("eastern"),
                "{case}"
            );
            let hers = searched(&stage, "harbor office").await;
            holds(&hers, [HERS, WITHHELD_TITLE], [SUM_CARRIED, RETOLD], &case);
            let now = pass(&stage, &rows, 45, "").await;
            holds(&now, [SUM_AHEAD, HERS], [SUM_CARRIED, LISTED], &case);
            assert!(
                !now.contains(SUM_LATER),
                "{case}: a later summary carries it too"
            );
            pass(&stage, &rows, 61, "They went on.").await;
            pass(&stage, &rows, 62, "They went on.").await;
            let prompts = std::mem::take(&mut *stage.producer.prompts.lock().unwrap()).concat();
            holds(
                &prompts,
                ["ask 45 word", HERS],
                ["answer 45 word", SUM_CARRIED],
                &case,
            );

            stage.handler.bind_route(test_route(SERVER), served.clone());
            let now = pass(&stage, &rows, 62, "").await;
            holds(
                &now,
                [SUM_AHEAD, SUM_CARRIED],
                [WITHHELD_TITLE, RETOLD],
                &case,
            );
            assert!(now.contains(LISTED), "{case}: {now}");
            assert!(
                searched(&stage, "eastern boats")
                    .await
                    .contains(SUM_CARRIED)
            );
        }
    }
}

/// Two servers answer, one behind the other. What was said between the two answers carries the first grant alone, and what came
/// behind both carries both. A session that carries one mark for all loses the first part with the second server.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_two_memory_servers_showed_goes_with_the_grant_that_ended() {
    let servers = [server("harbor"), server("market")];
    let [first, second] = servers.each_ref().map(mark_of);
    let turn = json!([
        { "types": "open the almanac" },
        { "says": AHEAD },
        { "types": "what did the harbor team decide?" },
        { "call": ["find", { "query": "ferry" }, answer(&first)] },
        { "says": RETOLD },
        { "types": "and the market?" },
        { "call": ["find", { "query": "stalls" }, answer(&second)] },
        { "says": "Stalls open late." },
        { "types": HERS },
    ]);
    for harness in ["pi", "opencode"] {
        let summed = [SUM_AHEAD, SUM_CARRIED, SUM_LATER];
        for (ended, kept) in [(0, &summed[..1]), (1, &summed[..2])] {
            let (stage, rows, now) = played(harness, &servers, &turn, &summed).await;
            let grants = stage.store.carried_grants(MINE).unwrap();
            let marks: Vec<_> = grants.iter().map(|grant| &grant.mark).collect();
            assert_eq!(marks, [&first, &second], "{harness}");
            assert!(
                summed.iter().all(|text| now.contains(text)),
                "{harness}: {now}"
            );
            stage.handler.unbind_route(test_route(SERVER + ended));
            let now = pass(&stage, &rows, 45, "").await;
            for text in summed {
                let case = format!("{harness}: without {ended}: {text}");
                assert_eq!(now.contains(text), kept.contains(&text), "{case}: {now}");
            }
        }
    }
}

/// A subagent's session carries the grants of the session that started it from its first message on, those in the person's
/// place among them, and a session carries those of a subagent from the message on that brings its answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_grant_goes_down_to_a_subagent_and_up_with_its_answer() {
    let [down, up] = ["harbor", "market"].map(|workspace| mark_of(&server(workspace)));
    let stage = Stage::under("opencode", listed(&[])).await;
    let grants = |session: &str| stage.store.carried_grants(session).unwrap();
    let grant = |mark: &str, since: u64| CarriedGrant {
        mark: mark.to_owned(),
        since,
    };
    let (rows, _) = rows_of("opencode", &turn(&down));
    pass(&stage, &rows, 0, "").await;
    assert_eq!(grants(MINE), [grant(&down, 4)]);

    let root = stage.project.to_str().unwrap().to_owned();
    for (route, child, parent, turn) in [
        (
            20,
            "started",
            Some(MINE),
            json!([{ "types": "look at the pier" }, { "says": "Looked." }]),
        ),
        (
            21,
            "asked",
            None,
            json!([{ "types": "ask" }, { "call": ["find", {}, answer(&up)] }]),
        ),
    ] {
        let bound = binding_with_harness(&root, "opencode", child);
        stage.handler.bind_route(test_route(route), bound);
        let (rows, _) = rows_of("opencode", &turn);
        let mut asked = request("opencode", &rows, 0, 1_000);
        asked = serde_json::from_str(&asked.to_string().replace(MINE, child)).unwrap();
        asked["is_subagent"] = json!(true);
        if let Some(parent) = parent {
            asked["parent_session_id"] = json!(parent);
        }
        let outcome = stage.handler.dispatch_value(test_route(route), asked).await;
        assert!(
            matches!(outcome, PreparedOutcome::Response { .. }),
            "{child}"
        );
        settled(&stage.handler).await;
    }
    assert_eq!(grants("started"), [grant(&down, 0)]);
    assert_eq!(grants("asked"), [grant(&up, 2)]);

    let report = json!([{ "types": "ask the other one" }, { "call": ["task", { "prompt": "ask" }, "It is late."] }]);
    let (mut later, _) = rows_of("opencode", &report);
    for (number, row) in later.iter_mut().enumerate() {
        row["info"]["id"] = json!(format!("later{number}"));
    }
    let parts = later[1]["parts"].as_array_mut().unwrap();
    let task = parts
        .iter_mut()
        .find(|part| part["type"] == "tool")
        .unwrap();
    task["state"]["metadata"]["sessionId"] = json!("asked");
    let rows: Vec<Value> = rows.into_iter().chain(later).collect();
    pass(&stage, &rows, 0, "").await;
    assert_eq!(grants(MINE), [grant(&down, 4), grant(&up, 9)]);
}

/// A mark is the word with 32 lower-case hexadecimal digits behind it in a tool's result. One that the person or the agent
/// writes is none, and neither is another form. Behind the fifteenth the rest are one mark that never stands, so a session
/// that was shown more keeps its first message of them, and a later pass counts them no second time.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_notes_the_marks_of_results_alone_and_sixteen_at_most() {
    let mark = |number: u64| format!("{}{number:032x}", portable_gateway::GRANT_MARK);
    let listed_marks =
        |range: std::ops::Range<u64>| range.map(mark).collect::<Vec<_>>().join("-7 ");
    let forms = [
        mark(90).to_uppercase(),
        mark(91)[..45].to_owned(),
        mark(92).replace("grant-", "grant_"),
    ];
    let turn = json!([
        { "types": format!("what is {}?", mark(93)) },
        { "says": format!("It is {}.", mark(94)), "call": ["find", {}, listed_marks(0..14) + &forms.join(" ")] },
        { "call": ["find", {}, listed_marks(13..30)] },
    ]);
    let stage = Stage::under("opencode", listed(&[])).await;
    let (rows, _) = rows_of("opencode", &turn);
    for _ in 0..2 {
        pass(&stage, &rows, 0, "").await;
        let grants = stage.store.carried_grants(MINE).unwrap();
        let expected = (0..15).map(|number| (mark(number), if number < 14 { 2 } else { 3 }));
        let expected: Vec<_> = expected.chain([(String::new(), 3)]).collect();
        let found: Vec<_> = grants.into_iter().map(|it| (it.mark, it.since)).collect();
        assert_eq!(found, expected);
        assert_eq!(stage.store.ended_since(&[]), None);
    }
}

/// Of the messages from the first one on that carries an ended grant, the summarizer is shown what the person typed alone.
/// In a session that another agent started it is shown nothing of them, since that agent stands in the person's place.
#[test]
fn the_summarizer_is_shown_what_the_person_typed_behind_an_ended_grant() {
    let mut added = transform::tests::item("added", 4, "an extension's words");
    added.ck.content_mut()[0].is_added = true;
    let messages = [
        transform::tests::item("ahead", 1, "typed"),
        transform::tests::assistant_tool_call("call", 2, "c1"),
        transform::tests::tool_result("result", 3, "c1", "told"),
        added,
        transform::tests::item("behind", 5, "typed"),
    ]
    .map(Arc::new);
    let none = transient::TransientTools::none();
    let blocks = wire::MessageProjection::new(&messages)
        .project(none)
        .unwrap()
        .blocks;
    for (since, shown) in [
        (None, &["ahead", "call", "result", "added", "behind"][..]),
        (Some(3), &["ahead", "call", "behind"]),
        (Some(1), &["ahead", "behind"]),
        (Some(0), &[]),
    ] {
        let given = carried_grants::withheld(&blocks, since);
        let given = given.iter().filter(|block| !block.transient);
        let given: Vec<_> = given.map(|block| &*block.mid).collect();
        assert_eq!(given, shown, "{since:?}");
    }
}

/// The commit by which the agent's memory tool stores `summary` under `id`, in the place of `replaces` where one is named.
fn stores(session: &str, project: &Path, id: &str, summary: &str, replaces: Option<&str>) -> Value {
    let spec = json!({ "decision_id": format!("dec-{id}"), "object_id": id, "domain_id": "memory",
        "decision_kind": "CONSTRAINTS", "payload": { "summary": summary, "rationale": "" },
        "source_id": "eidnara_memory", "source_revision": 1 + u8::from(replaces.is_some()) });
    let operation = match replaces {
        Some(old) => json!({ "op": "supersede_decision", "replaced_object_id": old, "spec": spec }),
        None => json!({ "op": "insert_decision", "spec": spec }),
    };
    let digest = sha256_hex(operation.to_string().as_bytes());
    json!({ "method": "kernel.commit", "session_id": session, "project_root": project,
        "intent": { "producer": "plugin", "operation_key": id, "request_digest": digest, "actor": "assistant", "cause": "made" },
        "tokens": [], "operations": [operation], "source_kind": "assistant" })
}

const LATER: u16 = 30;

/// What a later session of the project is given: the ids of its memories by a search and by their ids, which are alike, and
/// how many the user's list says are left out. The batch of verdicts, which is kept between two calls, says the same of the
/// corrected one.
async fn given(stage: &Stage, asked: &[&str]) -> (Vec<String>, u64) {
    let mut later = binding_with_harness(stage.project.to_str().unwrap(), stage.harness, "later");
    later.config = default_test_config();
    stage.handler.bind_route(test_route(LATER), later);
    let read = async |fields: Value| {
        let mut read = json!({ "method": "kernel.read", "session_id": "later", "project_root": stage.project,
            "surface": "explicit_search" });
        let fields = fields.as_object().unwrap().clone();
        read.as_object_mut().unwrap().extend(fields);
        tool_body(stage.handler.dispatch_value(test_route(LATER), read).await)
    };
    let ids = |page: &Value| {
        let rows = page["rows"]
            .as_array()
            .unwrap_or_else(|| panic!("{page}"))
            .iter();
        let ids = rows.map(|row| row["object"]["object_id"].as_str().unwrap().to_owned());
        let mut ids: Vec<_> = ids.filter(|id| asked.contains(&&**id)).collect();
        ids.sort_unstable();
        ids
    };
    let batch = json!({ "method": "kernel.eligibility.batch", "session_id": "later", "project_root": stage.project,
        "destination": "local", "candidates": [{ "object_id": "mem-mended", "source_revision": 2 }] });
    let batch = tool_body((stage.handler.dispatch_value(test_route(LATER), batch)).await);
    let is_judged_so = batch["verdicts"][0]["verdict"] == "ok";
    let list = read(json!({ "block_room": true })).await;
    assert_eq!(
        ids(&list).contains(&"mem-mended".to_owned()),
        is_judged_so,
        "{batch}"
    );
    let by_id = read(json!({ "object_ids": asked })).await;
    assert_eq!(ids(&list), ids(&by_id), "{list}, {by_id}");
    (ids(&list), list["access_ended"].as_u64().unwrap_or(0))
}

/// A memory and a note that the agent stores behind a memory server's first answer are given while the server runs, to each
/// later session of the project, and to none behind its end, be that the route's close or a new process of the daemon; the
/// user's list counts the memory. A server of the same workspace that runs again gives both back. What was stored ahead of
/// that answer stays throughout, and so do the same words where a session that was shown nothing stores them: they are a
/// memory of their own, which is tied to no other. A correction of the memory, also by such a session, goes with it, and in
/// the session that was shown the answer no memory of before is put in other words. A gateway's route and an export are given
/// none of it. Today's build keeps all of it. Rejects a mark for each record of the session, one that the list or the read by an id forgets,
/// one that a correction takes off, and one that stands in the process alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_the_agent_stored_of_a_memory_servers_answer_goes_and_comes_with_its_grant() {
    const ALL: [&str; 4] = ["mem-again", "mem-ahead", "mem-mended", "mem-pier"];
    let served = server("harbor");
    for harness in ["pi", "opencode"] {
        for end in ["a close", "a new process"] {
            let case = format!("{harness}, {end}");
            let mut stage = Stage::under(harness, listed(&[])).await;
            stage.handler.bind_route(test_route(SERVER), served.clone());
            let (rows, windows) = rows_of(harness, &turn(&mark_of(&served)));
            let project = stage.project.clone();
            let write = async |stage: &Stage, route: u16, commit: Value| {
                let answer = stage
                    .handler
                    .dispatch_value(test_route(route), commit)
                    .await;
                tool_body(answer)["state"]["kind"] == "available"
            };
            let noted = async |stage: &Stage, arguments: Value| {
                let note = json!({ "name": "eidnara_note", "arguments": arguments });
                tool_body(stage.handler.dispatch_value(test_route(7), note).await).to_string()
            };
            let notes = async |stage: &Stage| {
                let text = noted(stage, json!({ "action": "read" })).await;
                ["the almanac's page", "the pier's page"].map(|words| text.contains(words))
            };

            pass(&stage, &rows[..windows[1]], 0, "").await;
            assert!(
                write(&stage, 7, stores(MINE, &project, "mem-ahead", AHEAD, None)).await,
                "{case}"
            );
            noted(
                &stage,
                json!({ "action": "write", "content": "the almanac's page", "command_id": "n1" }),
            )
            .await;
            pass(&stage, &rows, 0, "").await;
            assert!(
                write(&stage, 7, stores(MINE, &project, "mem-pier", RETOLD, None)).await,
                "{case}"
            );
            noted(
                &stage,
                json!({ "action": "write", "content": "the pier's page", "command_id": "n2" }),
            )
            .await;
            let reworded = stores(MINE, &project, "mem-reworded", RETOLD, Some("mem-ahead"));
            assert!(!write(&stage, 7, reworded).await, "{case}");
            let conditional = json!({ "action": "write", "content": "the pier", "surface_condition": "at dawn", "command_id": "n3" });
            let refused = noted(&stage, conditional).await;
            assert!(
                refused.contains("the memory of another workspace"),
                "{case}: {refused}"
            );

            assert_eq!(
                given(&stage, &ALL).await,
                (vec!["mem-ahead".to_owned(), "mem-pier".to_owned()], 0),
                "{case}"
            );
            assert!(
                write(
                    &stage,
                    LATER,
                    stores("later", &project, "mem-again", RETOLD, None)
                )
                .await,
                "{case}"
            );
            let mended = stores(
                "later",
                &project,
                "mem-mended",
                SUM_CARRIED,
                Some("mem-pier"),
            );
            assert!(write(&stage, LATER, mended).await, "{case}");
            let held = ["mem-again", "mem-ahead", "mem-mended"]
                .map(str::to_owned)
                .to_vec();
            assert_eq!(given(&stage, &ALL).await, (held.clone(), 0), "{case}");
            assert_eq!(notes(&stage).await, [true, true], "{case}");

            if end == "a close" {
                stage.handler.unbind_route(test_route(SERVER));
            } else {
                stage = stage.restarted().await;
            }
            let left = ["mem-again", "mem-ahead"].map(str::to_owned).to_vec();
            assert_eq!(given(&stage, &ALL).await, (left, 1), "{case}");
            assert_eq!(notes(&stage).await, [true, false], "{case}");

            stage.handler.bind_route(test_route(SERVER), served.clone());
            assert_eq!(given(&stage, &ALL).await, (held, 0), "{case}");
            assert_eq!(notes(&stage).await, [true, true], "{case}");
            let gateways = binding_with_harness(project.to_str().unwrap(), "cli", "gw-own");
            stage.handler.bind_route(test_route(31), gateways);
            let read = json!({ "method": "kernel.read", "session_id": "gw-own", "project_root": project, "surface": "explicit_search" });
            let read = tool_body(stage.handler.dispatch_value(test_route(31), read).await);
            assert!(
                read.to_string().contains("mem-again") && !read.to_string().contains("mem-mended"),
                "{case}: {read}"
            );
            let export = json!({ "method": "kernel.project.export", "session_id": "gw-own", "project_root": project });
            let export = tool_body(stage.handler.dispatch_value(test_route(31), export).await);
            assert!(
                !export.to_string().contains("mem-mended"),
                "{case}: {export}"
            );
            assert_eq!(
                export["left_out"]["of_another_workspace"], 1,
                "{case}: {export}"
            );
        }
    }
}
