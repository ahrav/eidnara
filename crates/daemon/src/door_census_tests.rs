//! The door census of an outside seat (h361, explore/system, statement O2.3): one table of every method that the
//! dispatch names, against a route of another root and a route of another person that carry the session's id.
//!
//! It asserts nothing of the answers: it prints them. `cargo test -p daemon --all-features --lib door_census --
//! --nocapture` prints one `CENSUS` line a probe and a route: the method, the route, the answer's first bytes, the
//! tables of the memory store (and the three things that `held` adds) that changed behind the call, and whether the
//! answer holds a mark of the session's first root. One test fails where the dispatch names a method that the census
//! holds no probe for, which is the shape the census proposes: a door that is added gets a row, or the test fails.

use super::*;

/// The marks that the session's own root left: the two stored segments, a to-do, a note and the message ids of the pass.
const MARKS: [&str; 6] = [
    "the first segment",
    "the second segment",
    "falcon",
    "\"m2\"",
    "\"m4\"",
    "m1#0",
];

/// The persons of the two fixtures: the session was made by a route with no name, or by a route of `alice`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Maker {
    NoName,
    Alice,
}

fn bind_as(handler: &Handler, channel: u16, root: &Path, person: Option<&str>) {
    let mut binding = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "ses");
    binding.principal = person.map(str::to_owned);
    handler.bind_route(test_route(channel), binding);
}

/// `session_routed_at_a_second_root`, with the maker's name on route 7, marks of the first root in the session's rows,
/// and these routes under the session's id: 7 the maker's own; 8 at a second root with no name; 9 at the first root
/// as `bob`; 10 at the first root with no name; 11 at the first root as `alice`.
async fn census_site(maker: Maker) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, [PathBuf; 2]) {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, first) = handler_with_store(producer, default_test_config());
    let second = dir.path().join("other-project");
    std::fs::create_dir_all(&second).unwrap();
    let name = (maker == Maker::Alice).then_some("alice");
    bind_as(&handler, 7, &first, name);
    let pass = request(vec![ck("m1", 1, "a")]);
    let passed = call_transform_request_on_channel(&handler, 7, pass).await;
    assert_eq!(passed["committed"], json!(true), "{passed}");
    let segments = [
        stored_comp(1, 1, 2, "m2", "the first segment"),
        stored_comp(2, 3, 4, "m4", "the second segment"),
    ];
    store.append_history_segments("ses", &segments).unwrap();
    mint_drop_tag(&store, "m1#0");
    let todo = json!({
        "method": "todo_state.set",
        "session_id": "ses",
        "state_json": r#"[{"content":"falcon to-do","status":"in_progress","priority":"high"}]"#,
        "owner_message_id": "m1",
    });
    let set = answer_on(&handler, 7, todo).await;
    assert!(set.contains("\"ok\":true"), "{set}");
    let note = json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": "falcon note" } });
    let written = answer_on(&handler, 7, note).await;
    assert!(!written.contains("session_unresolved"), "{written}");
    bind_as(&handler, 8, &second, None);
    bind_as(&handler, 9, &first, Some("bob"));
    bind_as(&handler, 10, &first, None);
    bind_as(&handler, 11, &first, Some("alice"));
    (handler, store, dir, [first, second])
}

/// One line of the census.
fn line(maker: Maker, name: &str, route: u16, answer: &str, changes: &[String]) -> String {
    let marks: Vec<&str> = MARKS
        .iter()
        .copied()
        .filter(|mark| answer.contains(mark))
        .collect();
    let class = if answer == ANOTHER_ROOTS_SESSION {
        "refused:lineage"
    } else if answer.contains("\"ok\":true")
        || answer.contains("\"state\":")
        || answer.contains("\"content\":")
    {
        "served"
    } else {
        "other"
    };
    let shown: String = answer
        .chars()
        .take(150)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    format!(
        "CENSUS\t{maker:?}\t{name}\t{route}\t{class}\tmarks={marks:?}\tchanged={changes:?}\t{shown}"
    )
}

/// One request of each method that the dispatch names, as a plugin on a route of `root` sends it under the session's
/// id. `first` is the root that made the session: the authority methods name a project in their body, and the probe
/// names the first root's.
fn probes(root: &Path, first: &Path) -> Vec<(&'static str, Value)> {
    let root = root.to_str().unwrap();
    let first = first.to_str().unwrap();
    let kernel =
        |method: &str| json!({ "method": method, "session_id": "ses", "project_root": root });
    let facade = |name: &str, arguments: Value| json!({ "name": name, "arguments": arguments });
    let authority = |method: &str| json!({ "method": method, "context_store_uuid": "ctx-census", "project": first, "domain": "notes" });
    let evaluation = |method: &str| {
        json!({
            "method": method, "token": "none", "registration_generation": 0, "evaluator_instance": "census",
            "evaluator_slot": 0, "acquisition_id": "a", "claim_id": "c", "wait_ms": 0,
        })
    };
    let mut seed = authority("authority.seed");
    seed["rows"] = json!([{ "source_row_id": 1, "snapshot": {
        "id": 1, "project_path": first, "session_id": "ses", "content": "planted by the census",
    } }]);
    let classify = json!({
        "method": "memory_classifier.run_task",
        "session_id": "ses",
        "task": CLASSIFY_TASK,
        "command_id": "classify",
        "authority_generation": 1,
        "payload": classify_payload(&[test_memory_id(1)], TEST_CLASSIFY_TIMEOUT_MS),
    });
    let capture_text = "Always run the falcon suite before a release.";
    let mut probes = vec![
        ("status", json!({ "method": "status" })),
        ("status+session", status_of("status", json!("ses"))),
        ("health+session", status_of("health", json!("ses"))),
        (
            "diagnostics+session",
            status_of("diagnostics", json!("ses")),
        ),
        ("authority.status", authority("authority.status")),
        ("authority.prepare", authority("authority.prepare")),
        ("authority.seed", seed),
        ("authority.drain.begin", authority("authority.drain.begin")),
        ("guidance.get", light_surface_of_ses("guidance.get")),
        ("manifest.get", light_surface_of_ses("manifest.get")),
        (
            "memory.capture.next",
            json!({ "method": "memory.capture.next", "session_id": "ses", "model": "custom-native/model" }),
        ),
        (
            "memory.capture.submit",
            json!({ "method": "memory.capture.submit", "session_id": "ses", "lease": "none", "model": "custom-native/model", "output": "{}" }),
        ),
        (
            "memory.capture",
            json!({ "method": "memory.capture", "session_id": "ses", "messages": [{ "id": "u1", "role": "user", "text": capture_text }] }),
        ),
        (
            memory_reviewer::classifier_wire::NEXT,
            json!({ "method": memory_reviewer::classifier_wire::NEXT, "session_id": "ses", "classifier": "custom-native/model" }),
        ),
        (
            memory_reviewer::classifier_wire::SUBMIT,
            json!({ "method": memory_reviewer::classifier_wire::SUBMIT, "session_id": "ses", "classifier": "custom-native/model", "lease": "none", "output": "{}" }),
        ),
        (
            "memory.capture.status",
            json!({ "method": "memory.capture.status", "session_id": "ses" }),
        ),
        (
            "memory.capture.drop",
            json!({ "method": "memory.capture.drop", "session_id": "ses", "all": true, "preview": true }),
        ),
        ("memory_classifier.run_task", classify),
        (
            "transform",
            request(vec![ck("x1", 1, "another conversation")]),
        ),
        ("transform(window)", stored_window()),
        (
            "transform.boundary",
            json!({ "method": "transform.boundary", "session_id": "ses" }),
        ),
        ("state_sync", state_sync_of_ses()),
        ("agent_drops.append", drop_of_ses()),
        (
            "note.evaluate",
            json!({ "method": "note.evaluate", "session_id": "ses" }),
        ),
        (
            "note.evaluation.register",
            json!({ "method": "note.evaluation.register", "evaluator_instance": "census", "policy_version": 0, "capacity": 2, "wake_owned": false }),
        ),
        (
            "note.evaluation.heartbeat",
            evaluation("note.evaluation.heartbeat"),
        ),
        (
            "note.evaluation.unregister",
            evaluation("note.evaluation.unregister"),
        ),
        ("note.evaluation.next", evaluation("note.evaluation.next")),
        ("note.evaluation.renew", evaluation("note.evaluation.renew")),
        (
            "note.evaluation.complete",
            evaluation("note.evaluation.complete"),
        ),
        (
            "note.evaluation.abandon",
            evaluation("note.evaluation.abandon"),
        ),
        (
            "transform.ack",
            json!({ "method": "transform.ack", "session_id": "ses", "transform_pass_id": "pass-none" }),
        ),
        (
            "transform.nack",
            json!({ "method": "transform.nack", "session_id": "ses", "transform_pass_id": "pass-none" }),
        ),
        ("todo_state.set", todo_of_ses()),
        ("session.flush", flush_ses()),
        ("session.recomp", recomp_ses()),
        ("session.status", status_with_segments()),
        ("session.delete", delete_ses()),
        ("session.wrapup", wrapup_ses()),
        ("echo", json!({ "method": "echo" })),
        (
            "eidnara_memory",
            facade("eidnara_memory", json!({ "action": "list" })),
        ),
        (
            "eidnara_search",
            facade("eidnara_search", json!({ "query": "falcon", "limit": 5 })),
        ),
        (
            "eidnara_reduce",
            facade("eidnara_reduce", json!({ "drop": "1" })),
        ),
        (
            "eidnara_note",
            facade("eidnara_note", json!({ "action": "read", "filter": "all" })),
        ),
        (
            "eidnara_note(write)",
            facade(
                "eidnara_note",
                json!({ "action": "write", "content": "written by the census" }),
            ),
        ),
    ];
    for method in KERNEL_FAMILY {
        probes.push((method, kernel(method)));
    }
    probes
}

/// The methods whose handlers bind through `kernel_request` and its kin (`crates/daemon/src/kernel_routes/mod.rs`):
/// the route's session and root are checked against the body, and the rows are read by the route's reader.
const KERNEL_FAMILY: [&str; 24] = [
    "kernel.read",
    "kernel.chain",
    "kernel.project.show",
    "kernel.project.export",
    "kernel.commit",
    "kernel.eligibility.batch",
    "kernel.egress.decide",
    "kernel.artifact.ingest.begin",
    "kernel.artifact.ingest.page",
    "kernel.artifact.ingest.finish",
    "retrieval.query",
    "retrieval.prepare",
    "retrieval.apply",
    "retrieval.confirm",
    "review.list",
    "review.read",
    "review.accept",
    "review.use_outcome",
    "review.candidates",
    "search.lifecycle.status",
    "search.lifecycle.rebuild",
    "search.lifecycle.disable",
    "search.lifecycle.recover",
    "search.lifecycle.abandon",
];

/// The answer to a request on a route, whatever kind of outcome it is, and the names under which `held` differs
/// behind it. A transform goes the way the tree's tests send one.
async fn asked(
    handler: &Handler,
    store: &MemoryStore,
    channel: u16,
    name: &str,
    request: &Value,
) -> (String, Vec<String>) {
    let before = held(handler, store);
    let outcome = if name.starts_with("transform") && request.get("kind").is_some() {
        handler
            .handle_transform_applied_for_test(test_route(channel), request.clone())
            .await
    } else {
        handler
            .dispatch_value(test_route(channel), request.clone())
            .await
    };
    let answer = match outcome {
        PreparedOutcome::Response(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
        other => format!("{other:?}"),
    };
    let mut after = held(handler, store);
    after.retain(|member| !before.contains(member));
    (answer, after.into_iter().map(|(name, _)| name).collect())
}

async fn census_of(maker: Maker) {
    let count = {
        let (_, _, _dir, roots) = census_site(maker).await;
        probes(&roots[0], &roots[0]).len()
    };
    for at in 0..count {
        for route in [7_u16, 8, 9, 10] {
            let (handler, store, _dir, roots) = census_site(maker).await;
            let root = if route == 8 { &roots[1] } else { &roots[0] };
            let (name, request) = probes(root, &roots[0]).swap_remove(at);
            let (answer, changes) = asked(&handler, &store, route, name, &request).await;
            println!("{}", line(maker, name, route, &answer, &changes));
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn door_census_of_a_session_made_with_no_name() {
    census_of(Maker::NoName).await;
}

#[tokio::test(flavor = "current_thread")]
async fn door_census_of_a_session_made_by_alice() {
    census_of(Maker::Alice).await;
}

/// The method names of the dispatch's arms, read from its source: each string that stands ahead of an arm's `=>`,
/// and each constant by its value.
fn dispatch_arms() -> Vec<String> {
    let source = include_str!("lib.rs");
    let from = source
        .find("async fn dispatch_value_with_inbound_bytes(")
        .expect("the dispatch");
    let rest = &source[from..];
    let until = rest.find("fn has_transform_page_fields(").expect("its end");
    let constants = [
        (
            "memory_reviewer::classifier_wire::NEXT",
            memory_reviewer::classifier_wire::NEXT,
        ),
        (
            "memory_reviewer::classifier_wire::SUBMIT",
            memory_reviewer::classifier_wire::SUBMIT,
        ),
        ("query_route::OPERATION", query_route::OPERATION),
        ("edit_receipts::PREPARE", edit_receipts::PREPARE),
        ("edit_receipts::APPLY", edit_receipts::APPLY),
        ("edit_receipts::CONFIRM", edit_receipts::CONFIRM),
        ("memory_reviewer::wire::LIST", memory_reviewer::wire::LIST),
        ("memory_reviewer::wire::READ", memory_reviewer::wire::READ),
        (
            "memory_reviewer::wire::ACCEPT",
            memory_reviewer::wire::ACCEPT,
        ),
        (
            "memory_reviewer::wire::USE_OUTCOME",
            memory_reviewer::wire::USE_OUTCOME,
        ),
        (
            "contradiction_candidates::read::CANDIDATES",
            contradiction_candidates::read::CANDIDATES,
        ),
        (
            "search_lifecycle_wire::STATUS",
            search_lifecycle_wire::STATUS,
        ),
        (
            "search_lifecycle_wire::REBUILD",
            search_lifecycle_wire::REBUILD,
        ),
        (
            "search_lifecycle_wire::DISABLE",
            search_lifecycle_wire::DISABLE,
        ),
        (
            "search_lifecycle_wire::RECOVER",
            search_lifecycle_wire::RECOVER,
        ),
        (
            "search_lifecycle_wire::ABANDON",
            search_lifecycle_wire::ABANDON,
        ),
    ];
    let mut arms = Vec::new();
    let mut in_match = false;
    for text in rest[..until].lines() {
        let text = text.trim();
        in_match |= text.starts_with("return match method {");
        if !in_match {
            continue;
        }
        if text.starts_with("_ => unrecognized_request_error") {
            break;
        }
        // An arm opens a line with a string, with `| "..."`, or with a constant's path.
        let head = text.trim_start_matches("| ");
        if let Some(open) = head.strip_prefix('"') {
            let mut parts = open.split('"');
            arms.push(parts.next().unwrap().to_string());
            // `"health" | "status" | "diagnostics" => {` holds further names on its line.
            let mut more = parts;
            while let (Some(between), Some(next)) = (more.next(), more.next()) {
                if between.trim() == "|" {
                    arms.push(next.to_string());
                }
            }
        } else if let Some((path, _)) = head.split_once(" =>") {
            match constants.iter().find(|(name, _)| *name == path) {
                Some((_, value)) => arms.push((*value).to_string()),
                None if path.contains("::") => {
                    panic!("an arm of the dispatch by a constant the census does not know: {path}")
                }
                None => {}
            }
        }
    }
    arms
}

/// The facade's tools, which the dispatch reaches by `name` and `arguments` and not by a method.
const FACADE_TOOLS: [&str; 4] = [
    "eidnara_memory",
    "eidnara_search",
    "eidnara_reduce",
    "eidnara_note",
];

#[test]
fn the_dispatch_names_no_method_without_a_probe() {
    let arms = dispatch_arms();
    assert!(arms.len() > 60, "{} arms read: {arms:?}", arms.len());
    let root = Path::new("/census");
    let probed: Vec<String> = probes(root, root)
        .into_iter()
        .map(|(_, request)| {
            let named = ["method", "kind", "name"]
                .into_iter()
                .find_map(|key| request.get(key));
            named
                .and_then(Value::as_str)
                .expect("a probe names its method")
                .to_string()
        })
        .collect();
    // The drain's further names go one way (`handle_authority_drain_value`), which `authority.drain.begin` probes.
    let missing: Vec<&String> = arms
        .iter()
        .filter(|arm| !probed.contains(arm) && !arm.starts_with("authority.drain"))
        .collect();
    println!("CENSUS-ARMS\t{}\t{arms:?}", arms.len());
    assert!(
        missing.is_empty(),
        "methods of the dispatch with no probe: {missing:?}"
    );
    for tool in FACADE_TOOLS {
        assert!(probed.iter().any(|name| name == tool), "{tool}");
    }
}

/// The answer to a request on a route, whatever kind of outcome it is.
async fn said(handler: &Handler, channel: u16, request: Value) -> String {
    match handler.dispatch_value(test_route(channel), request).await {
        PreparedOutcome::Response(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
        other => format!("{other:?}"),
    }
}

fn shown(answer: &str) -> String {
    answer
        .chars()
        .take(400)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// The rows of `notes`, as `project_path|session_id|content`.
fn note_rows(store: &MemoryStore) -> Vec<String> {
    store
        .with_conn_for_test(|conn| {
            conn.prepare("SELECT project_path, session_id, content FROM notes ORDER BY id")?
                .query_map([], |row| {
                    let cells: [String; 3] = [
                        row.get(0)?,
                        row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                        row.get(2)?,
                    ];
                    Ok(cells.join("|"))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap()
}

/// A route of the second root, under a session of its own, names the first root's project in the body of three
/// `authority.prepare` calls. What its own `eidnara_note` is answered behind them, and where its write lands.
#[tokio::test(flavor = "current_thread")]
async fn door_census_authority_prepare_points_a_second_root_at_the_first_roots_notes() {
    use sha2::{Digest, Sha256};
    let (handler, store, _dir, roots) = census_site(Maker::NoName).await;
    let first = roots[0].to_str().unwrap().to_string();
    let mut binding = binding_with_harness(
        roots[1].to_str().unwrap(),
        OPENCODE_HARNESS,
        "its-own-session",
    );
    binding.principal = None;
    handler.bind_route(test_route(12), binding);
    let list =
        json!({ "name": "eidnara_note", "arguments": { "action": "read", "filter": "all" } });
    let before = said(&handler, 12, list.clone()).await;
    println!(
        "SEQ\tprepare\t1 list on the second root's own session, before\t{}",
        shown(&before)
    );
    let key = |phase: &str| json!({ "method": "authority.prepare", "context_store_uuid": "ctx-census", "project": first, "domain": "notes", "phase": phase });
    let begun = said(&handler, 12, key("begin")).await;
    println!("SEQ\tprepare\t2 begin\t{}", shown(&begun));
    let generation = generation_of(&begun);
    let mut complete = key("complete");
    complete["generation"] = generation.clone();
    complete["checksum_expected"] = json!(format!("{:x}", Sha256::digest(b"[]")));
    println!(
        "SEQ\tprepare\t3 complete\t{}",
        shown(&said(&handler, 12, complete).await)
    );
    let mut ack = key("ack");
    ack["generation"] = generation;
    println!(
        "SEQ\tprepare\t4 ack\t{}",
        shown(&said(&handler, 12, ack).await)
    );
    let after = said(&handler, 12, list.clone()).await;
    println!(
        "SEQ\tprepare\t5 list on the second root's own session, after\t{}",
        shown(&after)
    );
    println!(
        "SEQ\tprepare\t5 holds the first root's note\t{}",
        after.contains("falcon note")
    );
    let write = json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": "heron note of the second root" } });
    println!(
        "SEQ\tprepare\t6 write on the second root's own session\t{}",
        shown(&said(&handler, 12, write).await)
    );
    for row in note_rows(&store) {
        println!(
            "SEQ\tprepare\t7 notes row\t{}",
            row.replace(&first, "<first root>")
                .replace(roots[1].to_str().unwrap(), "<second root>")
        );
    }
    let own = said(&handler, 7, list).await;
    println!(
        "SEQ\tprepare\t8 list on the first root's route holds the second's note\t{}",
        own.contains("heron note")
    );
}

/// A route of the second root sends one `authority.seed` that names the first root's project. Where the row lands,
/// and whether the first root's own session is given it.
#[tokio::test(flavor = "current_thread")]
async fn door_census_authority_seed_writes_a_note_under_the_first_root() {
    let (handler, store, _dir, roots) = census_site(Maker::NoName).await;
    let first = roots[0].to_str().unwrap().to_string();
    let (_, seed) = probes(&roots[1], &roots[0])
        .into_iter()
        .find(|(name, _)| *name == "authority.seed")
        .unwrap();
    println!(
        "SEQ\tseed\t1 request\t{}",
        shown(&seed.to_string().replace(&first, "<first root>"))
    );
    println!(
        "SEQ\tseed\t2 answer on route 8\t{}",
        shown(&said(&handler, 8, seed).await)
    );
    for row in note_rows(&store) {
        println!(
            "SEQ\tseed\t3 notes row\t{}",
            row.replace(&first, "<first root>")
        );
    }
    let list =
        json!({ "name": "eidnara_note", "arguments": { "action": "read", "filter": "all" } });
    let own = said(&handler, 7, list).await;
    println!(
        "SEQ\tseed\t4 list on the first root's route\t{}",
        shown(&own)
    );
    println!(
        "SEQ\tseed\t4 holds the planted note\t{}",
        own.contains("planted by the census")
    );
}

/// A message of the first root waits for a model under the session's id. What a route of the second root, bound under
/// the same session id and harness, is told of it, and what its drop of all that waits takes.
#[tokio::test(flavor = "current_thread")]
async fn door_census_capture_queue_of_the_first_root_from_the_second() {
    let (handler, store, dir, first) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let second = dir.path().join("other-project");
    std::fs::create_dir_all(&second).unwrap();
    handler.bind_route(test_route(7), capture_binding(&first, "pi"));
    handler.bind_route(test_route(8), capture_binding(&second, "pi"));
    let source = memory_store::memory_capture::CaptureSource {
        project: &capture_key(&first),
        harness: "pi",
        session_id: "ses",
        message_id: "u1",
        role: "user",
        text: "Always run the falcon suite before a release.",
    };
    store.enqueue_memory_capture(source, now_ms()).unwrap();
    let ask = |route: u16, body: Value| {
        let mut request = json!({ "session_id": "ses" });
        for (name, value) in body.as_object().unwrap() {
            request[name] = value.clone();
        }
        said(&handler, route, request)
    };
    let status = json!({ "method": "memory.capture.status" });
    println!(
        "SEQ\tcapture\t1 status on the first root\t{}",
        shown(&ask(7, status.clone()).await)
    );
    println!(
        "SEQ\tcapture\t2 status on the second root\t{}",
        shown(&ask(8, status.clone()).await)
    );
    let capture = json!({ "method": "memory.capture", "messages": [{ "id": "u9", "role": "user", "text": "Always tag the heron release in June." }] });
    println!(
        "SEQ\tcapture\t3 capture on the second root under the same session id\t{}",
        shown(&ask(8, capture).await)
    );
    let count = json!({ "method": "memory.capture.drop", "all": true, "preview": true });
    let counted = ask(8, count).await;
    println!(
        "SEQ\tcapture\t4 count of all that waits, asked on the second root\t{}",
        shown(&counted)
    );
    let mut drop = json!({ "method": "memory.capture.drop", "all": true, "preview": false });
    if let Some(through) = serde_json::from_str::<Value>(&counted)
        .ok()
        .and_then(|v| v.get("through").cloned())
    {
        drop["through"] = through;
    }
    println!(
        "SEQ\tcapture\t5 drop of all that waits, sent on the second root\t{}",
        shown(&ask(8, drop).await)
    );
    println!(
        "SEQ\tcapture\t6 status on the first root, after\t{}",
        shown(&ask(7, status).await)
    );
}

/// The first root holds a conditional note of its own. A route of the second root, under a session of its own, reads
/// its notes ahead of and behind three `authority.prepare` calls that name the first root's project.
#[tokio::test(flavor = "current_thread")]
async fn door_census_authority_prepare_gives_a_second_root_the_first_roots_conditional_note() {
    use sha2::{Digest, Sha256};
    let (handler, store, _dir, roots) = census_site(Maker::NoName).await;
    let first = roots[0].to_str().unwrap().to_string();
    store
        .insert_project_note(NoteWriteInput {
            project_path: &first,
            route_project_root: Some(&first),
            session_id: Some("ses"),
            content: "falcon conditioned note of the first root",
            surface_condition: Some("when the release is cut"),
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: None,
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: 1,
        })
        .unwrap();
    handler.bind_route(
        test_route(12),
        binding_with_harness(
            roots[1].to_str().unwrap(),
            OPENCODE_HARNESS,
            "its-own-session",
        ),
    );
    let read =
        json!({ "name": "eidnara_note", "arguments": { "action": "read", "filter": "all" } });
    let before = said(&handler, 12, read.clone()).await;
    println!(
        "SEQ\tconditional\t1 read on the second root, before\t{}",
        shown(&before)
    );
    let key = |phase: &str| json!({ "method": "authority.prepare", "context_store_uuid": "ctx-census", "project": first, "domain": "notes", "phase": phase });
    let begun = said(&handler, 12, key("begin")).await;
    let generation = generation_of(&begun);
    let mut complete = key("complete");
    complete["generation"] = generation.clone();
    complete["checksum_expected"] = json!(format!("{:x}", Sha256::digest(b"[]")));
    said(&handler, 12, complete).await;
    let mut ack = key("ack");
    ack["generation"] = generation;
    let acked = said(&handler, 12, ack).await;
    println!(
        "SEQ\tconditional\t2 state behind begin, complete and ack\t{}",
        state_of(&acked)
    );
    let after = said(&handler, 12, read).await;
    println!(
        "SEQ\tconditional\t3 read on the second root, after\t{}",
        shown(&after)
    );
    println!(
        "SEQ\tconditional\t3 holds the first root's conditional note\t{}",
        after.contains("falcon conditioned note")
    );
}

/// `transform.boundary` on the session's own route, on a route of another root and on a route of another person, once
/// a pass has folded the session's first messages.
#[tokio::test(flavor = "current_thread")]
async fn door_census_transform_boundary_on_another_root_and_for_another_person() {
    for maker in [Maker::NoName, Maker::Alice] {
        let (handler, _store, _dir, _roots) = census_site(maker).await;
        let window = (1..=5).map(|ordinal| ck(&format!("m{ordinal}"), ordinal, "a"));
        let folded = handler
            .handle_transform_applied_for_test(test_route(7), request(window.collect()))
            .await;
        assert!(matches!(folded, PreparedOutcome::Response(_)), "{folded:?}");
        let boundary = || json!({ "method": "transform.boundary", "session_id": "ses" });
        for route in [7_u16, 8, 9, 10] {
            let answer = said(&handler, route, boundary()).await;
            println!("SEQ\tboundary\t{maker:?} route {route}\t{}", shown(&answer));
        }
    }
}

/// A session that moved: its window proves it at a second root, where its passes are served. What `memory.capture`
/// answers there while a message of the first root is kept in the queue.
#[tokio::test(flavor = "current_thread")]
async fn door_census_capture_of_a_session_that_moved_to_a_second_root() {
    let (handler, store, dir, first) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let second = dir.path().join("other-project");
    std::fs::create_dir_all(&second).unwrap();
    handler.bind_route(test_route(7), capture_binding(&first, "pi"));
    let pass = handler
        .handle_transform_applied_for_test(test_route(7), request(vec![ck("m1", 1, "a")]))
        .await;
    assert!(matches!(pass, PreparedOutcome::Response(_)), "{pass:?}");
    let capture = |id: &str, text: &str| json!({ "method": "memory.capture", "session_id": "ses", "messages": [{ "id": id, "role": "user", "text": text }] });
    let at_first = said(
        &handler,
        7,
        capture("u1", "Always run the falcon suite before a release."),
    )
    .await;
    println!(
        "SEQ\tmoved\t1 capture at the first root\t{}",
        shown(&at_first)
    );
    handler.bind_route(test_route(8), capture_binding(&second, "pi"));
    let window = vec![ck("m1", 1, "a"), ck("m2", 2, "b")];
    let moved = handler
        .handle_transform_applied_for_test(test_route(8), request(window))
        .await;
    let moved = match moved {
        PreparedOutcome::Response(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
        other => format!("{other:?}"),
    };
    println!(
        "SEQ\tmoved\t2 pass of the same conversation at the second root\t{}",
        shown(&moved).chars().take(160).collect::<String>()
    );
    let at_second = said(
        &handler,
        8,
        capture("u2", "Always tag the heron release in June."),
    )
    .await;
    println!(
        "SEQ\tmoved\t3 capture at the second root\t{}",
        shown(&at_second)
    );
    let rows = store
        .with_conn_for_test(|conn| {
            conn.prepare("SELECT session_id, message_id, substr(project, 1, 12) FROM memory_capture_jobs ORDER BY rowid")?
                .query_map([], |row| Ok(format!("{}|{}|{}", row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap();
    println!(
        "SEQ\tmoved\t4 rows of memory_capture_jobs (session|message|project digest's first 12)\t{rows:?}"
    );
}

/// What a door goes by when it decides whose rows a request reads or writes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Door {
    /// The lineage rule (`bound_session`, `ask_lineage`, `resolve_facade_scope`): a route of another root, or of
    /// another person than the one whose mark the session holds, is refused and changes nothing.
    Lineage,
    /// `ask_lineage_of_pass`: the lineage rule, which a window that shows the session lifts for another root.
    Window,
    /// `management_binding`, and the person's part of the rule (`ask_lineage_of_person`): the route's own session id on
    /// whatever root, refused to another person than the one whose mark the session holds there.
    Binding,
    /// The route's reader (`kernel_request` and its kin, `closed_binding`): the project's digest and the person's term
    /// key the rows, and no row of a session table is read by the session's id.
    Reader,
    /// A project that the request's body names; no route is asked.
    Body,
    /// The project that the notes authority holds for the route's root (`resolve_note_evaluator_project`).
    Evaluator,
    /// The whole data root, or nothing at all.
    DataRoot,
}

/// One row a probe: the door that its method goes by today. A method that the dispatch gains gets a probe and a row
/// here, or `the_dispatch_names_no_method_without_a_probe` and `the_doors_go_by_what_the_table_says` fail.
const DOORS: [(&str, Door); 45] = [
    ("status", Door::DataRoot),
    ("status+session", Door::Lineage),
    ("health+session", Door::Lineage),
    ("diagnostics+session", Door::Lineage),
    ("authority.status", Door::Body),
    ("authority.prepare", Door::Body),
    ("authority.seed", Door::Body),
    ("authority.drain.begin", Door::Body),
    ("guidance.get", Door::Lineage),
    ("manifest.get", Door::Lineage),
    ("memory.capture.next", Door::Reader),
    ("memory.capture.submit", Door::Reader),
    ("memory.capture", Door::Reader),
    ("memory.review.classify.next", Door::Reader),
    ("memory.review.classify.submit", Door::Reader),
    ("memory.capture.status", Door::Reader),
    ("memory.capture.drop", Door::Reader),
    ("memory_classifier.run_task", Door::Lineage),
    ("transform", Door::Window),
    ("transform(window)", Door::Window),
    ("transform.boundary", Door::Binding),
    ("state_sync", Door::Lineage),
    ("agent_drops.append", Door::Lineage),
    ("note.evaluate", Door::DataRoot),
    ("note.evaluation.register", Door::Evaluator),
    ("note.evaluation.heartbeat", Door::Evaluator),
    ("note.evaluation.unregister", Door::Evaluator),
    ("note.evaluation.next", Door::Evaluator),
    ("note.evaluation.renew", Door::Evaluator),
    ("note.evaluation.complete", Door::Evaluator),
    ("note.evaluation.abandon", Door::Evaluator),
    ("transform.ack", Door::Lineage),
    ("transform.nack", Door::Lineage),
    ("todo_state.set", Door::Lineage),
    ("session.flush", Door::Lineage),
    ("session.recomp", Door::Lineage),
    ("session.status", Door::Lineage),
    ("session.delete", Door::Lineage),
    ("session.wrapup", Door::Lineage),
    ("echo", Door::DataRoot),
    ("eidnara_memory", Door::Lineage),
    ("eidnara_search", Door::Lineage),
    ("eidnara_reduce", Door::Lineage),
    ("eidnara_note", Door::Lineage),
    ("eidnara_note(write)", Door::Lineage),
];

fn door_of(name: &str) -> Door {
    if KERNEL_FAMILY.contains(&name) {
        return Door::Reader;
    }
    let row = DOORS.iter().find(|(probe, _)| *probe == name);
    row.unwrap_or_else(|| panic!("no row of the doors' table for {name}"))
        .1
}

/// The answer and the changes of probe `at` on `route` of a fresh site.
async fn probe_on(maker: Maker, at: usize, route: u16) -> (&'static str, String, Vec<String>) {
    let (handler, store, _dir, roots) = census_site(maker).await;
    let root = if route == 8 { &roots[1] } else { &roots[0] };
    let (name, request) = probes(root, &roots[0]).swap_remove(at);
    let (answer, changes) = asked(&handler, &store, route, name, &request).await;
    (name, answer, changes)
}

/// Each door does what its row says, for a route of another root under the session's id (route 8) and for a route
/// of another person at the session's own root (route 9 of a session that `alice` made).
#[tokio::test(flavor = "current_thread")]
async fn the_doors_go_by_what_the_table_says() {
    let count = probes(Path::new("/census"), Path::new("/census")).len();
    let refused =
        |answer: &str, changes: &[String]| answer == ANOTHER_ROOTS_SESSION && changes.is_empty();
    let mut by_door = std::collections::BTreeMap::<String, usize>::new();
    for at in 0..count {
        let (name, own, _) = probe_on(Maker::NoName, at, 7).await;
        let (_, root, root_changes) = probe_on(Maker::NoName, at, 8).await;
        let (_, person, person_changes) = probe_on(Maker::Alice, at, 9).await;
        let door = door_of(name);
        *by_door.entry(format!("{door:?}")).or_default() += 1;
        assert_ne!(
            own, ANOTHER_ROOTS_SESSION,
            "{name}: the session's own route"
        );
        match door {
            Door::Lineage => {
                assert!(
                    refused(&root, &root_changes),
                    "{name} at another root: {root} {root_changes:?}"
                );
                assert!(
                    refused(&person, &person_changes),
                    "{name} for another person: {person} {person_changes:?}"
                );
            }
            Door::Window => {
                let shows = name == "transform(window)";
                assert_eq!(
                    refused(&root, &root_changes),
                    !shows,
                    "{name} at another root: {root}"
                );
                assert!(
                    refused(&person, &person_changes),
                    "{name} for another person: {person}"
                );
            }
            Door::Binding => {
                assert_ne!(
                    root, ANOTHER_ROOTS_SESSION,
                    "{name} at another root asks the lineage rule"
                );
                assert!(
                    refused(&person, &person_changes),
                    "{name} for another person: {person} {person_changes:?}"
                );
            }
            Door::Reader | Door::Body | Door::Evaluator | Door::DataRoot => {
                assert_ne!(
                    root, ANOTHER_ROOTS_SESSION,
                    "{name} at another root asks the lineage rule"
                );
                assert_ne!(
                    person, ANOTHER_ROOTS_SESSION,
                    "{name} for another person asks the lineage rule"
                );
            }
        }
    }
    println!("CENSUS-DOORS\t{count} probes\t{by_door:?}");
}

/// The rows of `user_memories`, which hold no project, no session and no person.
fn profile_rows(store: &MemoryStore) -> Vec<String> {
    store.load_active_user_memories().unwrap()
}

/// One `state_sync` with a `user_profile` on a route of another project, or of another person, under a session of its
/// own. What the store holds behind it, and what the first root's next pass is sent.
#[tokio::test(flavor = "current_thread")]
async fn door_census_state_sync_writes_the_profile_that_every_session_is_sent() {
    for (maker, at_second_root, person) in [
        (Maker::NoName, true, None),
        (Maker::Alice, false, Some("bob")),
    ] {
        let (handler, store, _dir, roots) = census_site(maker).await;
        let root = if at_second_root { &roots[1] } else { &roots[0] };
        let mut binding =
            binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "its-own-session");
        binding.principal = person.map(str::to_owned);
        handler.bind_route(test_route(12), binding);
        let who = format!(
            "{maker:?}, the other route at the {} root as {person:?}",
            if at_second_root { "second" } else { "first" }
        );
        println!(
            "SEQ\tprofile\t{who}\t1 profile rows before\t{:?}",
            profile_rows(&store)
        );
        let sync = json!({
            "method": "state_sync",
            "shadow_generation": 0,
            "expected_shadow_seq": 0,
            "acked_watermarks": {},
            "user_profile": ["heron: always answer in the second route's words"],
        });
        println!(
            "SEQ\tprofile\t{who}\t2 state_sync on the other route\t{}",
            shown(&said(&handler, 12, sync).await)
        );
        println!(
            "SEQ\tprofile\t{who}\t3 profile rows after\t{:?}",
            profile_rows(&store)
        );
        let window = (1..=6).map(|ordinal| ck(&format!("m{ordinal}"), ordinal, "a"));
        let pass = handler
            .handle_transform_applied_for_test(test_route(7), request(window.collect()))
            .await;
        let pass = match pass {
            PreparedOutcome::Response(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
            other => format!("{other:?}"),
        };
        let at = pass.find("heron");
        let around =
            at.map(|at| pass[at.saturating_sub(60)..(at + 60).min(pass.len())].to_string());
        println!(
            "SEQ\tprofile\t{who}\t4 the session's own next pass holds the line\t{}\t{:?}",
            at.is_some(),
            around
        );
    }
}

/// `transform.boundary` gives the session's anchors to the session's own routes, to a route of another root, named or
/// not, which discovers ahead of its first transform, and to a route with no name; a route of another person at the
/// session's root is refused, as it is each call that asks the lineage rule. The wrong implementations that this
/// rejects: the anchors answered to whoever binds the session's id, as the default branch does at `6bfd10abc`, and a
/// refusal by the root.
#[tokio::test(flavor = "current_thread")]
async fn transform_boundary_is_refused_to_another_person_and_by_no_root() {
    // Written out from Section 7.10.2 of the wire document for the site's two segments: newest first, each by the
    // message that ends it.
    const ANCHORS: &str = r#"{"anchors":[{"mid":"m4","sequence":2},{"mid":"m2","sequence":1}]}"#;
    let boundary = || json!({ "method": "transform.boundary", "session_id": "ses" });
    for maker in [Maker::NoName, Maker::Alice] {
        let (handler, _store, _dir, roots) = census_site(maker).await;
        let window = (1..=5).map(|ordinal| ck(&format!("m{ordinal}"), ordinal, "a"));
        let folded = handler
            .handle_transform_applied_for_test(test_route(7), request(window.collect()))
            .await;
        assert!(matches!(folded, PreparedOutcome::Response(_)), "{folded:?}");
        bind_as(&handler, 13, &roots[1], Some("carol"));
        for route in [7_u16, 8, 10, 11, 13] {
            let answer = said(&handler, route, boundary()).await;
            assert_eq!(answer, ANCHORS, "{maker:?} route {route}");
        }
        let bob = said(&handler, 9, boundary()).await;
        match maker {
            // The session holds no person's mark there, and the root is its own.
            Maker::NoName => assert_eq!(bob, ANCHORS),
            Maker::Alice => assert_eq!(bob, ANOTHER_ROOTS_SESSION),
        }
    }
}

/// A pass whose window shows the session, sent at a second root on a route that names another person than the one
/// who made the session at the first.
#[tokio::test(flavor = "current_thread")]
async fn door_census_window_at_another_root_as_another_person() {
    let (handler, store, _dir, roots) = census_site(Maker::Alice).await;
    bind_as(&handler, 13, &roots[1], Some("bob"));
    let (answer, changes) =
        asked(&handler, &store, 13, "transform(window)", &stored_window()).await;
    println!(
        "{}",
        line(
            Maker::Alice,
            "transform(window) as bob at the second root",
            13,
            &answer,
            &changes
        )
    );
    let status = said(&handler, 13, status_with_segments()).await;
    println!(
        "SEQ\tperson-root\tsession.status as bob at the second root, behind that pass\t{}",
        shown(&status).chars().take(300).collect::<String>()
    );
    let own = said(&handler, 7, status_with_segments()).await;
    println!(
        "SEQ\tperson-root\tsession.status as alice at the first root, behind that pass\t{}",
        shown(&own).chars().take(120).collect::<String>()
    );
}

/// A message of `alice` waits for a model at a root. What routes of `bob` and of no name at the same root, and a
/// route of `bob` at a second root, are told of it by the capture family, and what their drop of all that waits takes.
#[tokio::test(flavor = "current_thread")]
async fn door_census_capture_queue_of_another_person() {
    let (handler, store, dir, first) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let second = dir.path().join("other-project");
    std::fs::create_dir_all(&second).unwrap();
    let named = |root: &Path, person: Option<&str>| SessionBinding {
        principal: person.map(str::to_owned),
        ..capture_binding(root, "pi")
    };
    handler.bind_route(test_route(7), named(&first, Some("alice")));
    handler.bind_route(test_route(9), named(&first, Some("bob")));
    handler.bind_route(test_route(10), named(&first, None));
    handler.bind_route(test_route(13), named(&second, Some("bob")));
    let ask = |route: u16, body: Value| {
        let mut request = json!({ "session_id": "ses" });
        for (name, value) in body.as_object().unwrap() {
            request[name] = value.clone();
        }
        said(&handler, route, request)
    };
    let capture = |id: &str, text: &str| json!({ "method": "memory.capture", "messages": [{ "id": id, "role": "user", "text": text }] });
    let own = ask(
        7,
        capture("u1", "Always run the falcon suite before a release."),
    )
    .await;
    println!("SEQ\tcapture-person\t1 capture as alice\t{}", shown(&own));
    let status = json!({ "method": "memory.capture.status" });
    println!(
        "SEQ\tcapture-person\t2 status as alice\t{}",
        shown(&ask(7, status.clone()).await)
    );
    for (route, who) in [
        (9, "bob at the same root"),
        (10, "no name at the same root"),
        (13, "bob at a second root"),
    ] {
        println!(
            "SEQ\tcapture-person\t3 status as {who}\t{}",
            shown(&ask(route, status.clone()).await)
        );
        let count = json!({ "method": "memory.capture.drop", "all": true, "preview": true });
        let counted = ask(route, count).await;
        println!(
            "SEQ\tcapture-person\t4 count of all that waits, as {who}\t{}",
            shown(&counted)
        );
        let mut drop = json!({ "method": "memory.capture.drop", "all": true, "preview": false });
        if let Some(through) = serde_json::from_str::<Value>(&counted)
            .ok()
            .and_then(|v| v.get("through").cloned())
        {
            drop["through"] = through;
        }
        println!(
            "SEQ\tcapture-person\t5 drop of all that waits, as {who}\t{}",
            shown(&ask(route, drop).await)
        );
        let again = ask(
            route,
            capture("u9", "Always tag the heron release in June."),
        )
        .await;
        println!(
            "SEQ\tcapture-person\t6 capture under the same session id, as {who}\t{}",
            shown(&again)
        );
        println!(
            "SEQ\tcapture-person\t7 status as alice behind it\t{}",
            shown(&ask(7, status.clone()).await)
        );
    }
    let rows = store
        .with_conn_for_test(|conn| {
            conn.prepare("SELECT message_id, length(project), abandoned_at_ms IS NOT NULL FROM memory_capture_jobs ORDER BY rowid")?
                .query_map([], |row| Ok(format!("{}|{}|{}", row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, bool>(2)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap();
    println!(
        "SEQ\tcapture-person\t8 rows of memory_capture_jobs (message|length of the reader's key|dropped)\t{rows:?}"
    );
}

/// The generation that an `authority.prepare` answered, or null where it was refused.
fn generation_of(answer: &str) -> Value {
    let answer = serde_json::from_str::<Value>(answer).ok();
    answer.map_or(Value::Null, |answer| {
        answer["authority"]["generation"].clone()
    })
}

/// The state that an `authority.prepare` answered, or the refusal's words.
fn state_of(answer: &str) -> String {
    match serde_json::from_str::<Value>(answer) {
        Ok(answer) => answer["authority"]["state"].to_string(),
        Err(_) => answer.to_string(),
    }
}

/// An authority method names the project of its own route alone: the route's root, where the authority holds no
/// project for it. On a route of a second root that names the first root's project, `status`, `prepare`, `seed` and
/// the drain are refused and change nothing; on the first root's own route `seed` and `prepare` are served. The wrong
/// implementation that this rejects is the default branch's at `6bfd10abc`, where the body's project is taken as it
/// stands and a route of another root writes a note under the first root.
#[tokio::test(flavor = "current_thread")]
async fn an_authority_method_names_the_project_of_its_own_route() {
    const REFUSED: &str =
        "authority_project_mismatch: the authority project is not the one of this route";
    let names = [
        "authority.status",
        "authority.prepare",
        "authority.seed",
        "authority.drain.begin",
    ];
    for name in names {
        let (handler, store, _dir, roots) = census_site(Maker::NoName).await;
        let probe = |route_root: &Path| {
            let all = probes(route_root, &roots[0]);
            all.into_iter().find(|(probe, _)| *probe == name).unwrap().1
        };
        // Route 8 stands at the second root and names the first root's project.
        let (answer, changes) = asked(&handler, &store, 8, name, &probe(&roots[1])).await;
        assert_eq!(
            (answer.as_str(), changes.len()),
            (REFUSED, 0),
            "{name} at another root"
        );
        // Route 7 stands at the first root and names it.
        let (own, changes) = asked(&handler, &store, 7, name, &probe(&roots[0])).await;
        assert_ne!(own, REFUSED, "{name} on its own route");
        match name {
            "authority.seed" => {
                assert!(changes.iter().any(|table| table == "notes"), "{changes:?}")
            }
            "authority.prepare" => assert!(
                changes.iter().any(|table| table == "authority"),
                "{changes:?}"
            ),
            _ => {}
        }
    }
}
