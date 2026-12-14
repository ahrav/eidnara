//! Tests for the storing of pasted blocks (`memory.pasted_text.enabled`) through the handler:
//! the capture helper enqueues messages and answers the extraction request as the host's
//! native extractor would.

use super::*;

/// Runs one capture round on route 7: enqueues `messages`, claims the
/// batch, and submits `memories(message)` as the extractor's memories
/// for each message. Returns the extraction request the round sent.
async fn capture_round(
    handler: &HandlerCore,
    messages: Value,
    memories: impl Fn(&Value) -> Value,
) -> String {
    enqueue(handler, messages).await;
    extraction_round(handler, memories).await
}

/// Enqueues `messages` on route 7 through `memory.capture`, with no client
/// that splits them.
async fn enqueue(handler: &HandlerCore, messages: Value) {
    enqueue_on(handler, ROUTE_7, messages).await;
}

/// Route 7 and the session it is bound to.
const ROUTE_7: (u16, &str) = (7, "ses");

/// Enqueues `messages` through `memory.capture` on a route and the session
/// it is bound to.
async fn enqueue_on(handler: &HandlerCore, (route, session): (u16, &str), messages: Value) {
    let request = json!({"method":"memory.capture","session_id":session,"model":"test/model","messages":messages,"pasted_text_reading":"on"});
    assert_eq!(
        tool_body(
            handler
                .handle_memory_capture(test_route(route), &request)
                .await
        )["state"],
        "accepted"
    );
}

/// Claims the queued sources of route 7 and submits `memories(message)` as
/// the extractor's memories for each. Returns the extraction request.
async fn extraction_round(handler: &HandlerCore, memories: impl Fn(&Value) -> Value) -> String {
    extraction_round_on(handler, ROUTE_7, memories).await
}

/// [`extraction_round`] on a route and the session it is bound to: the
/// route claims the queued sources of its project and harness, whichever
/// session sent them.
async fn extraction_round_on(
    handler: &HandlerCore,
    (route, session): (u16, &str),
    memories: impl Fn(&Value) -> Value,
) -> String {
    let next =
        json!({"method":"memory.capture.next","session_id":session,"model":"custom-native/model"});
    let work = tool_body(
        handler
            .handle_native_capture_next(test_route(route), &next)
            .await,
    );
    assert_eq!(work["state"], "work");
    let request = work["prompt"].as_str().unwrap().to_owned();
    let prompt: Value = serde_json::from_str(&request).unwrap();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| json!({"message_id":message["id"],"memories":memories(message)}))
        .collect();
    let output = json!({"version":1,"decisions":decisions});
    let submission = json!({"method":"memory.capture.submit","session_id":session,"lease":work["lease"],"model":work["model"],"output":output.to_string()});
    assert_eq!(
        tool_body(
            handler
                .handle_native_capture_submit(test_route(route), &submission)
                .await
        )["state"],
        "processed"
    );
    request
}

/// A handler whose route 7 captures for session `ses` of a Pi harness,
/// with the user's key that stores pasted blocks on or off.
async fn pasted_text_handler(
    pasted_text: bool,
) -> (
    Handler,
    Arc<ProducerState>,
    Arc<MemoryStore>,
    tempfile::TempDir,
    PathBuf,
) {
    let state = Arc::new(ProducerState::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&state), default_test_config()).await;
    handler.bind_route(test_route(7), capture_binding(&project, "pi"));
    set_pasted_text(&handler, pasted_text);
    (handler, state, store, dir, project)
}

/// Binds route 7 to capture for session `ses` of a Pi harness in `project`.
fn bind_project(handler: &HandlerCore, project: &Path) {
    handler.bind_route(test_route(7), capture_binding(project, "pi"));
}

/// Sets what the handler reads as the user's `memory.pasted_text.enabled`
/// from now on, as an edit of the user's configuration file does for a
/// daemon. No route is bound again.
fn set_pasted_text(handler: &HandlerCore, pasted_text: bool) {
    handler
        .pasted_text_switch
        .store(pasted_text, std::sync::atomic::Ordering::SeqCst);
}

/// A binding for session `ses` of a Pi harness in `project` whose saved
/// settings hold the key on or off. Capture does not read this copy.
fn pasted_text_binding(project: &Path, pasted_text: bool) -> SessionBinding {
    let binding = capture_binding(project, "pi");
    SessionBinding {
        config: DaemonConfig {
            memory_pasted_text: pasted_text,
            ..binding.config.clone()
        },
        ..binding
    }
}

/// The memory rows explicit search serves as each row's object id,
/// category, visibility, and stored text: oldest commit first, and by
/// category within one commit.
fn searchable_rows(
    handler: &HandlerCore,
    project: &Path,
) -> Vec<(String, String, kernel::SurfaceVisibility, String)> {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    )
    .unwrap();
    let mut rows: Vec<_> = read
        .rows
        .iter()
        .map(|row| {
            let decision = &read.decisions[&row.object.object_id];
            (
                (
                    row.object.created_commit_seq,
                    decision.decision_kind.clone(),
                ),
                row.object.object_id.clone(),
                row.visibility,
                decision.payload.summary.clone(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows.into_iter()
        .map(|((_, kind), id, visibility, text)| (id, kind, visibility, text))
        .collect()
}

/// The rationale of the one pasted block explicit search serves.
fn pasted_rationale(handler: &HandlerCore, project: &Path) -> String {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    )
    .unwrap();
    let mut pasted = read
        .decisions
        .values()
        .filter(|decision| decision.decision_kind == "PASTED_TEXT");
    let rationale = pasted
        .next()
        .expect("a pasted block")
        .payload
        .rationale
        .clone();
    assert!(pasted.next().is_none(), "one pasted block");
    rationale
}

/// [`searchable_rows`] without the object ids.
fn searchable_memories(
    handler: &HandlerCore,
    project: &Path,
) -> Vec<(String, kernel::SurfaceVisibility, String)> {
    searchable_rows(handler, project)
        .into_iter()
        .map(|(_, kind, visibility, text)| (kind, visibility, text))
        .collect()
}

const LEAD_IN: &str =
    "The staging import stopped again after the schema change, this is what the worker printed:";
const PASTED_REPORT: &str = "The staging import stopped again after the schema change, this is what the worker printed:\n\n```\n14:02:11 loading batch 31 of 40\n14:02:12 row 8841: column \"region\" is null\n14:02:12 import stopped, 30 batches committed\n```";
/// A message whose one sentence the test extractor quotes as another
/// source's words, which stores a labeled memory for search.
const RELAYED: &str = "The worker log also says: import stopped after a null region.";

/// The test extractor: one memory for [`RELAYED`], none for any other
/// message.
fn relayed_memory(message: &Value) -> Value {
    if message["text"] == RELAYED {
        json!([{"category":"CONSTRAINTS","content":"The import stops on a null region.","quote":RELAYED,"speaker":"other","lifetime":"status"}])
    } else {
        json!([])
    }
}

fn pasted_row(text: &str) -> (String, kernel::SurfaceVisibility, String) {
    (
        "PASTED_TEXT".to_owned(),
        kernel::SurfaceVisibility::Labeled,
        format!("From a user message: {text}"),
    )
}

fn labeled_row(text: &str) -> (String, kernel::SurfaceVisibility, String) {
    (
        "CONSTRAINTS".to_owned(),
        kernel::SurfaceVisibility::Labeled,
        format!("User stated: {text}"),
    )
}

#[tokio::test]
async fn a_pasted_block_is_stored_for_search_with_the_paragraph_before_it() {
    let (handler, state, _store, _dir, project) = pasted_text_handler(true).await;
    // The extractor returns no memory for the report and keeps a rule of
    // the user's, which is approved, delivered, and judged.
    let rule = "Use pnpm for installs in this repository.";
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":PASTED_REPORT},
            {"id":"native-user-2","role":"user","text":RELAYED},
            {"id":"native-user-3","role":"user","text":rule},
        ]),
        |message| {
            if message["text"] == rule {
                json!([{"category":"PROJECT_RULES","content":"Installs use pnpm.","quote":rule,"speaker":"user","lifetime":"lasting"}])
            } else {
                relayed_memory(message)
            }
        },
    )
    .await;
    let rows = searchable_rows(&handler, &project);
    let pasted_id = rows[0].0.clone();
    // The stored text holds the block once: the rationale names where the
    // text came from and does not repeat it.
    let rationale: Value = serde_json::from_str(&pasted_rationale(&handler, &project)).unwrap();
    assert_eq!(rationale["session"], "ses");
    assert_eq!(rationale["message"], "native-user-1");
    assert_eq!(rationale["speaker"], "other");
    assert!(rationale.get("quote").is_none(), "{rationale}");
    let stored: Vec<_> = rows
        .into_iter()
        .map(|(_, kind, visibility, text)| (kind, visibility, text))
        .collect();
    assert_eq!(
        stored,
        [
            pasted_row(PASTED_REPORT),
            labeled_row(RELAYED),
            (
                "PROJECT_RULES".to_owned(),
                kernel::SurfaceVisibility::Visible,
                format!("User stated: {rule}")
            ),
        ],
        "the report is stored whole, labeled, beside the extractor's memories"
    );
    let read = canonical_memory::read_project_memory(
        &handler.kernel,
        &kernel_routes::ProjectBinding::new(&project),
        "a-later-session",
        4000.0,
    );
    assert_eq!(
        read.rows()
            .iter()
            .map(|row| row.content.as_str())
            .collect::<Vec<_>>(),
        [format!("User stated: {rule}")],
        "a later session's block holds the rule and no pasted block"
    );
    let next =
        json!({"method":"memory.capture.next","session_id":"ses","model":"custom-native/model"});
    assert_eq!(
        tool_body(
            handler
                .handle_native_capture_next(test_route(7), &next)
                .await
        )["state"],
        "ready"
    );
    handler.tasks.close();
    handler.tasks.wait().await;
    let calls = state.attempts.lock().unwrap().clone();
    let [judging] = calls.as_slice() else {
        panic!("the drained queue asks one judging call: {}", calls.len());
    };
    assert_eq!(judging.system, block_order::SYSTEM_PROMPT);
    assert!(judging.prompt.contains(rule), "{}", judging.prompt);
    assert!(
        !judging.prompt.contains(&pasted_id) && !judging.prompt.contains("loading batch 31"),
        "the judging call asks about the rule and not about the pasted block: {}",
        judging.prompt
    );
}

#[tokio::test]
async fn a_stored_pasted_block_is_offered_to_no_extraction_and_moves_no_id() {
    let bash = "Ran `make import`\n```\n14:02:12 import stopped, 30 batches committed\n```";
    let reply = "I ran the import and this is the tail of its log:\n```\n14:02:12 import stopped, 30 batches committed\n```";
    // The extractor keeps the report's own sentence, so the report's job
    // holds a memory of the extractor's beside the pasted block. A memory's
    // id names its place in its job's plan, and a later request carries the
    // id, so the request differs unless the block follows that memory.
    let extractor = |message: &Value| {
        if message["text"] == PASTED_REPORT {
            json!([{"category":"CONSTRAINTS","content":"The staging import stops after the schema change.","quote":LEAD_IN,"speaker":"user","lifetime":"status"}])
        } else {
            relayed_memory(message)
        }
    };
    // Both runs capture for one project path, each in a store and a
    // Kernel of its own, so a memory has the same id in both. Neither
    // Kernel has a writer beside capture, so the two commit histories are
    // equal and a memory has the same commit sequence in both; a host whose
    // search lifecycle publishes a claim for each stored memory commits
    // once more for a pasted block, which moves the sequences of later
    // memories.
    let shared = tempfile::tempdir().unwrap();
    let project = shared.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let mut requests = Vec::new();
    for pasted_text in [false, true] {
        let (handler, _state, _store, _dir, _) = pasted_text_handler(pasted_text).await;
        bind_project(&handler, &project);
        let first = capture_round(
            &handler,
            json!([
                {"id":"native-user-1","role":"user","text":PASTED_REPORT},
                {"id":"native-bash-1","role":"user","text":bash},
                {"id":"native-assistant-1","role":"assistant","text":reply},
                {"id":"native-user-2","role":"user","text":RELAYED},
            ]),
            extractor,
        )
        .await;
        // Only the user's own message stores its block: a Pi bash
        // execution and an assistant message hold a block as well.
        let mut expected = vec![labeled_row(LEAD_IN), labeled_row(RELAYED)];
        if pasted_text {
            expected.insert(1, pasted_row(PASTED_REPORT));
        }
        assert_eq!(searchable_memories(&handler, &project), expected);
        // The later message shares the report's words, so a stored
        // report would rank as an existing memory if capture offered it.
        let later = capture_round(
            &handler,
            json!([{"id":"native-user-3","role":"user","text":"The staging import stopped on a null region again after the schema change."}]),
            extractor,
        )
        .await;
        let offered: Value = serde_json::from_str(&later).unwrap();
        let mut offered: Vec<&str> = offered["existing_memories"]
            .as_array()
            .unwrap()
            .iter()
            .map(|memory| memory["content"].as_str().unwrap())
            .collect();
        offered.sort_unstable();
        assert_eq!(
            offered,
            [
                format!("User stated: {LEAD_IN}"),
                format!("User stated: {RELAYED}")
            ],
            "the request offers the extractor's memories, each with its id, and no pasted block"
        );
        requests.push((first, later));
    }
    assert_eq!(
        requests[0], requests[1],
        "with equal commit histories each extraction request is the same bytes with the key on as with it off"
    );
}

#[tokio::test]
async fn a_pasted_block_is_stored_as_the_redacted_text_or_not_at_all() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    // The capture queue holds a message's text redacted, so the stored
    // block holds the redaction where the user pasted a credential.
    let environment = "The deploy script printed its environment before it failed:\n```\nDB_PASSWORD='correct-horse-battery-staple'\nexit status 3\n```";
    // The second line of this block is longer than a memory, so the
    // stored text would end at the first line, an assignment with
    // nothing after it on its line. The store's scan of a frozen plan
    // reads such an assignment as a credential, and the plan freezes
    // without the block. The fence names no output, so the extractor's
    // memory gains no failure line of the block and the pasted block is
    // the plan's only refused text.
    let framing = "The release job for PR 812 fails:";
    let cut = format!(
        "{framing}\n```dotenv\nERROR: required secret is empty: NPM_TOKEN=\n{}\n```",
        "retrying the upload step ".repeat(100)
    );
    // Under a bare fence the extractor's memory also gains the failure
    // line of the block, which the scan refuses as well: the plan drops the
    // pasted block first and the failure line second, and freezes with the
    // quotation alone.
    let publishing = "The publish job for PR 813 fails:";
    let chained = format!(
        "{publishing}\n```\nERROR: required secret is empty: NPM_TOKEN=\n{}\n```",
        "retrying the upload step ".repeat(100)
    );
    // Here the failure line lies past the head the pasted block keeps, so
    // the store refuses the plan for the line the extractor's memory
    // gained and for nothing of the pasted block: the plan drops the
    // failure line and freezes with the quotation and the pasted block.
    let deploying = "The deploy job for PR 814 fails:";
    let distant = format!(
        "{deploying}\n```\n{}ERROR: required secret is empty: NPM_TOKEN=\n```",
        "retrying the upload step\n".repeat(60)
    );
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":environment},
            {"id":"native-user-2","role":"user","text":cut},
            {"id":"native-user-3","role":"user","text":chained},
            {"id":"native-user-4","role":"user","text":distant},
        ]),
        |message| {
            let text = message["text"].as_str().unwrap();
            match [framing, publishing, deploying].into_iter().find(|line| text.starts_with(line)) {
                Some(line) => json!([{"category":"CONSTRAINTS","content":"A job of the pull request fails.","quote":line,"speaker":"user"}]),
                None => json!([]),
            }
        },
    )
    .await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (4, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [
            pasted_row(
                "The deploy script printed its environment before it failed:\n```\nDB_PASSWORD='<REDACTED:db_password>'\nexit status 3\n```"
            ),
            labeled_row(framing),
            labeled_row(publishing),
            labeled_row(deploying),
            pasted_row(&format!(
                "{deploying}\n```\n{}\n…\n```",
                ["retrying the upload step"; 38].join("\n")
            )),
        ]
    );
}

/// Route 8 and the session it is bound to: a session that connected
/// earlier, whose saved settings hold the key on.
const EARLIER: (u16, &str) = (8, "earlier");

/// Binds [`EARLIER`] beside route 7 on the shared capture queue of
/// `project`: route 7's saved settings hold the key off, and the earlier
/// session's hold it on.
fn bind_earlier_session(handler: &HandlerCore, project: &Path) {
    handler.bind_route(test_route(7), pasted_text_binding(project, false));
    handler.bind_route(
        test_route(EARLIER.0),
        SessionBinding {
            session: EARLIER.1.to_owned(),
            ..pasted_text_binding(project, true)
        },
    );
}

/// The user's key as it stands when the request that queues a source reads it decides, for
/// every route, whichever session sent the source and whatever the route saved at its bind.
/// After the user turned the key off, a session that connected while it was on extracts a
/// later session's report, and its own, and neither plan holds a pasted block. With the key
/// on, a report queued by a session whose saved settings hold it off stores the block.
#[tokio::test]
async fn the_users_key_decides_for_every_route_whatever_the_route_saved_at_its_bind() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(false).await;
    bind_earlier_session(&handler, &project);
    let own = "The export job printed this:\n```\nexit status 2\n```";
    // The plans are frozen and not yet published, so both can be read.
    capture_waits(&handler, Duration::ZERO);
    enqueue(
        &handler,
        json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]),
    )
    .await;
    enqueue_on(
        &handler,
        EARLIER,
        json!([{"id":"native-user-2","role":"user","text":own}]),
    )
    .await;
    extraction_round_on(&handler, EARLIER, relayed_memory).await;
    let plans = frozen_plans(&store);
    assert_eq!(plans.len(), 2);
    for plan in &plans {
        assert!(!plan.contains("PASTED_TEXT"), "{plan}");
    }
    capture_waits(&handler, Duration::from_secs(3));
    assert_eq!(drain_plans_on(&handler, &store, EARLIER).await, "ready");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (2, 0));
    assert_eq!(searchable_memories(&handler, &project), []);
    // The control: the user turns the key on, and the session whose saved
    // settings hold it off extracts a report the other session sent.
    set_pasted_text(&handler, true);
    enqueue_on(
        &handler,
        EARLIER,
        json!([{"id":"native-user-3","role":"user","text":own}]),
    )
    .await;
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(searchable_memories(&handler, &project), [pasted_row(own)]);
}

/// The reader a daemon gives capture follows the user's configuration file
/// as it stands at each call: the key's default while there is no file, the
/// file's value once it is written, and the new value after an edit. A file
/// that no longer parses gives `false` and not the `true` of the last file
/// that did.
#[test]
fn the_key_is_read_from_the_users_configuration_file_at_each_call() {
    let home = tempfile::tempdir().unwrap();
    let directory = home.path().join("eidnara");
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join("eidnara.jsonc");
    // Each rewrite carries its own modification time, so the test does not
    // rest on the reader seeing a change the filesystem's clock granularity
    // would give one timestamp; the reader keeps no cache.
    let write = |enabled: &str, age_seconds: u64| {
        std::fs::write(
            &file,
            format!(r#"{{ "memory": {{ "pasted_text": {{ "enabled": {enabled} }} }} }}"#),
        )
        .unwrap();
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(std::time::SystemTime::now() - Duration::from_secs(age_seconds))
            .unwrap();
    };
    let base = home.path().to_str().unwrap().to_owned();
    let key = crate::memory_capture::PastedTextKey::of_user_tier(move || {
        (Some(base.clone().into()), None)
    });
    assert_eq!(key.enabled(), DaemonConfig::default().memory_pasted_text);
    write("true", 50);
    assert!(key.enabled());
    write("false", 40);
    assert!(!key.enabled());
    write("true", 30);
    assert!(key.enabled());
    // The value is cut off, so the file is no JSON.
    write("", 20);
    assert!(!key.enabled());
    write("true", 10);
    assert!(key.enabled());
}

#[tokio::test]
async fn session_deletion_leaves_a_pasted_block_as_it_leaves_any_captured_memory() {
    let (handler, _state, _store, _dir, project) = pasted_text_handler(true).await;
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":PASTED_REPORT},
            {"id":"native-user-2","role":"user","text":RELAYED},
        ]),
        relayed_memory,
    )
    .await;
    let deleted = handler
        .core
        .handle_session_delete_value(
            test_route(7),
            &json!({"method":"session.delete","session_id":"ses"}),
        )
        .await;
    assert!(!matches!(deleted, PreparedOutcome::Error { .. }));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT), labeled_row(RELAYED)]
    );
}

/// A user message of exactly `bytes` bytes: a sentence about `job`, and
/// under it a fenced block of short lines.
fn report_of(job: &str, bytes: usize) -> String {
    let (head, tail) = (format!("The {job} export wrote this:\n```\n"), "\n```");
    let mut body = String::new();
    while head.len() + body.len() + tail.len() < bytes {
        body.push_str("exported one shard\n");
    }
    body.truncate(bytes - head.len() - tail.len());
    let report = format!("{head}{body}{tail}");
    assert_eq!(report.len(), bytes);
    report
}

#[tokio::test]
async fn a_whole_message_stores_its_pasted_block_and_a_fragment_stores_none() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    // The plugins and the transform checkpoint split a message over 16 KiB
    // into fragments. A client of the route that sends a longer message
    // whole, under the message's own id, has its block stored like any
    // whole message: the route bounds one request at 65,536 bytes
    // (`validate_capture_messages`), and nothing else bounds a message.
    // The reports differ from their first line on, so their stored texts
    // are memories of their own.
    let (at, over) = (
        report_of("nightly", 16 * 1024),
        report_of("weekly", 16 * 1024 + 1),
    );
    // A fragment of a longer message reaches capture under a hashed id and
    // stores no block, however short it is.
    let fragment = format!("{}:0", "ab".repeat(32));
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":at},
            {"id":"native-user-2","role":"user","text":over},
            {"id":fragment,"role":"user","text":PASTED_REPORT},
            {"id":"native-user-3","role":"user","text":RELAYED},
        ]),
        relayed_memory,
    )
    .await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (4, 0));
    let stored = searchable_memories(&handler, &project);
    let [(first, _, nightly), (second, _, weekly), relayed] = stored.as_slice() else {
        panic!("two pasted blocks and the extractor's memory: {stored:?}");
    };
    assert_eq!(
        (first.as_str(), second.as_str()),
        ("PASTED_TEXT", "PASTED_TEXT")
    );
    for (text, report) in [(nightly, &at), (weekly, &over)] {
        assert!(
            report.starts_with(
                text.strip_prefix("From a user message: ")
                    .and_then(|text| text.strip_suffix("\n…\n```"))
                    .expect("the label, the omission mark and the closing fence")
            ),
            "{text}"
        );
    }
    assert_eq!(*relayed, labeled_row(RELAYED));
    // One request over the route's bound is refused whole.
    let request = json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":[
        {"id":"native-user-4","role":"user","text":report_of("yearly", 64 * 1024 + 1)},
    ]});
    assert!(matches!(
        handler.handle_memory_capture(test_route(7), &request).await,
        PreparedOutcome::Error { ref code, .. } if code == "invalid_params"
    ));
}

#[tokio::test]
async fn a_message_the_transform_checkpoint_enqueues_stores_its_pasted_block() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let messages = [capture_ingress("native-user-1", "user", PASTED_REPORT, 1)];
    assert_eq!(
        handler
            .checkpoint_transform_sources(
                Arc::clone(&store),
                &capture_binding(&project, "pi"),
                &typed_capture_transform_request(&messages),
                1,
            )
            .await,
        1
    );
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)]
    );
}

#[tokio::test]
async fn a_plan_holds_pasted_blocks_only_within_its_bound_on_memories() {
    // Sixty-four sentences, each a paragraph of its own, and three reports.
    let sentences: Vec<String> = (1..=64)
        .map(|rule| format!("The vendor note {rule} of the audit applies to the importer."))
        .collect();
    let reports: Vec<String> = (1..=3)
        .map(|run| format!("Run {run} of the importer printed:\n```\nrun {run} done\n```"))
        .collect();
    let message = format!("{}\n\n{}", sentences.join("\n\n"), reports.join("\n\n"));
    for (extracted, pasted) in [(64, 0), (62, 2)] {
        let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
        capture_round(
            &handler,
            json!([{"id":"native-user-1","role":"user","text":message}]),
            |_| {
                Value::Array(
                    sentences[..extracted]
                        .iter()
                        .map(|sentence| json!({"category":"CONSTRAINTS","content":sentence,"quote":sentence,"speaker":"other","lifetime":"status"}))
                        .collect(),
                )
            },
        )
        .await;
        let status = store.memory_capture_status(&capture_key(&project)).unwrap();
        assert_eq!((status.completed, status.failed), (1, 0), "{extracted}");
        let stored = searchable_memories(&handler, &project);
        // The rows of one commit are read in no order of their own.
        let texts = |kind: &str| -> Vec<String> {
            let mut texts: Vec<String> = stored
                .iter()
                .filter(|(stored_kind, _, _)| stored_kind == kind)
                .map(|(_, _, text)| text.clone())
                .collect();
            texts.sort();
            texts
        };
        assert_eq!(texts("CONSTRAINTS").len(), extracted, "{extracted}");
        let expected: Vec<String> = reports[..pasted]
            .iter()
            .map(|report| format!("From a user message: {report}"))
            .collect();
        assert_eq!(texts("PASTED_TEXT"), expected, "{extracted}");
    }
}

/// The frozen plans the queue still holds, in the order they were queued.
fn frozen_plans(store: &MemoryStore) -> Vec<String> {
    store
        .with_conn_for_test(|conn| {
            let mut statement = conn.prepare(
                "SELECT prepared_json FROM memory_capture_jobs
                 WHERE prepared_json IS NOT NULL ORDER BY rowid",
            )?;
            statement
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()
        })
        .unwrap()
}

/// Drains the plans the queue holds on route 7 and returns the answer's
/// state.
async fn drain_plans(handler: &HandlerCore, store: &MemoryStore) -> String {
    drain_plans_on(handler, store, ROUTE_7).await
}

/// [`drain_plans`] on a route and the session it is bound to.
async fn drain_plans_on(
    handler: &HandlerCore,
    store: &MemoryStore,
    (route, session): (u16, &str),
) -> String {
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0")
        .unwrap();
    let next =
        json!({"method":"memory.capture.next","session_id":session,"model":"custom-native/model"});
    tool_body(
        handler
            .handle_native_capture_next(test_route(route), &next)
            .await,
    )["state"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn capture_waits(handler: &HandlerCore, plan_commit_budget: Duration) {
    handler.native_capture.lock().unwrap().set_waits_for_test(
        crate::memory_capture::CaptureWaits {
            plan_commit_budget,
            commit_wait: Duration::from_secs(2),
        },
    );
}

/// A source keeps the answer of the request that queued it through its submission and its
/// plan's publication, neither of which asks. A source queued with the key on freezes its
/// pasted block though the user turns the key off before its extraction answer is submitted,
/// and the plan stores the block though the key is off before it is published and while every
/// read of the key is held, so neither step waits for a read. A source queued with the key off
/// holds no block, and stores none though the key is on again when its plan is published.
#[tokio::test]
async fn a_frozen_plan_keeps_its_answer_when_the_user_file_changes_before_publication() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    enqueue(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":PASTED_REPORT},
            {"id":"native-user-2","role":"user","text":RELAYED},
        ]),
    )
    .await;
    // The user turns the key off before the extraction answer, and the key's reads do not
    // return; with no time to commit, the submission freezes its plans and publishes none.
    set_pasted_text(&handler, false);
    let (release, holder) = hold_key_reads(&handler);
    capture_waits(&handler, Duration::ZERO);
    tokio::time::timeout(
        Duration::from_secs(60),
        extraction_round(&handler, relayed_memory),
    )
    .await
    .expect("the submission waits for no read");
    release.send(()).unwrap();
    holder.join().unwrap();
    let plans = frozen_plans(&store);
    assert_eq!(plans.len(), 2);
    assert!(plans[0].contains("PASTED_TEXT"), "{}", plans[0]);
    assert_eq!(searchable_memories(&handler, &project), []);
    // The key stays off, and its reads are held again. The route stays bound as it was.
    let (release, holder) = hold_key_reads(&handler);
    capture_waits(&handler, Duration::from_secs(3));
    let drained = tokio::time::timeout(Duration::from_secs(60), drain_plans(&handler, &store))
        .await
        .expect("the publication waits for no read");
    release.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(drained, "ready");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (2, 0));
    let stored = [pasted_row(PASTED_REPORT), labeled_row(RELAYED)];
    assert_eq!(searchable_memories(&handler, &project), stored);
    // Frozen with the key off, published with it on.
    capture_waits(&handler, Duration::ZERO);
    capture_round(
        &handler,
        json!([{"id":"native-user-3","role":"user","text":PASTED_REPORT}]),
        relayed_memory,
    )
    .await;
    let plans = frozen_plans(&store);
    assert_eq!(plans.len(), 1);
    assert!(!plans[0].contains("PASTED_TEXT"), "{}", plans[0]);
    set_pasted_text(&handler, true);
    capture_waits(&handler, Duration::from_secs(3));
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (3, 0));
    assert_eq!(searchable_memories(&handler, &project), stored);
}

/// A plan's pasted blocks are its last memories, so the extractor's memory of a plan that holds
/// one has the id it has in a build with the key off.
#[tokio::test]
async fn a_pasted_block_leaves_the_other_memories_of_its_plan_their_ids() {
    let source = || json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]);
    let shared = tempfile::tempdir().unwrap();
    let project = shared.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let (control, _state, _store, _dir, _) = pasted_text_handler(false).await;
    bind_project(&control, &project);
    capture_round(&control, source(), report_sentence).await;
    let expected = searchable_rows(&control, &project);
    assert_eq!(expected.len(), 1);
    assert_eq!(expected[0].3, format!("User stated: {LEAD_IN}"));
    let (handler, _state, _store, _dir, _) = pasted_text_handler(true).await;
    bind_project(&handler, &project);
    capture_round(&handler, source(), report_sentence).await;
    let (pasted, others): (Vec<_>, Vec<_>) = searchable_rows(&handler, &project)
        .into_iter()
        .partition(|row| row.1 == "PASTED_TEXT");
    assert_eq!(pasted.len(), 1, "{pasted:?}");
    assert_eq!(others, expected);
}

/// The extractor keeps the report's own sentence, so one plan holds a memory
/// of the extractor's and the pasted block.
fn report_sentence(message: &Value) -> Value {
    if message["text"] == PASTED_REPORT {
        json!([{"category":"CONSTRAINTS","content":"The staging import stops after the schema change.","quote":LEAD_IN,"speaker":"user","lifetime":"status"}])
    } else {
        json!([])
    }
}

/// Keeps each read of the handler's key from returning until the returned
/// sender is used or dropped.
fn hold_key_reads(
    handler: &HandlerCore,
) -> (std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>) {
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (holding, holds) = std::sync::mpsc::channel();
    let hold = Arc::clone(&handler.pasted_text_hold);
    let holder = std::thread::spawn(move || {
        let _held = hold.lock().unwrap();
        holding.send(()).unwrap();
        let _ = released.recv();
    });
    holds.recv().unwrap();
    (release, holder)
}

/// The ask of a request that queues a source waits for its read at most a tenth of a second.
/// An answer that is not known by then holds off: the source's plan is frozen with its other
/// memories and without its pasted block, which the publication then cannot add, and the round
/// waits for no read past its cutoff.
#[tokio::test]
async fn a_request_whose_ask_does_not_answer_holds_off() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let (release, holder) = hold_key_reads(&handler);
    tokio::time::timeout(
        Duration::from_secs(60),
        capture_round(
            &handler,
            json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]),
            report_sentence,
        ),
    )
    .await
    .expect("the request waits for no read past its cutoff");
    release.send(()).unwrap();
    holder.join().unwrap();
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (1, 0));
    let rows = searchable_rows(&handler, &project);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].3, format!("User stated: {LEAD_IN}"));
}

#[tokio::test]
async fn a_plan_committed_with_the_key_on_completes_as_committed_once_the_key_is_off() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    // The Kernel commits each plan and the queue refuses the completion,
    // so the plans stay frozen with their commits made.
    store
        .execute_tag_sql_for_test(
            "CREATE TRIGGER hold_plans BEFORE UPDATE ON memory_capture_jobs
             WHEN NEW.commit_seq IS NOT NULL BEGIN SELECT RAISE(ABORT,'held'); END",
        )
        .unwrap();
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":PASTED_REPORT},
            {"id":"native-user-2","role":"user","text":RELAYED},
        ]),
        relayed_memory,
    )
    .await;
    let committed = [pasted_row(PASTED_REPORT), labeled_row(RELAYED)];
    assert_eq!(searchable_memories(&handler, &project), committed);
    assert_eq!(frozen_plans(&store).len(), 2);
    // With the key off, the same plans replay their receipts: nothing is
    // written again and nothing committed is taken back.
    set_pasted_text(&handler, false);
    store
        .execute_tag_sql_for_test("DROP TRIGGER hold_plans")
        .unwrap();
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (2, 0));
    assert_eq!(searchable_memories(&handler, &project), committed);
}

#[tokio::test]
async fn the_same_block_sent_twice_is_stored_twice() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    // A memory's id names its job and its place in the job's plan, like
    // every captured memory's, so a report the user sends again is a
    // memory of its own.
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":PASTED_REPORT},
            {"id":"native-user-2","role":"user","text":PASTED_REPORT},
        ]),
        relayed_memory,
    )
    .await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (2, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT), pasted_row(PASTED_REPORT)]
    );
    // A job is one message of one session, so a message that reaches the
    // queue again under another session, under the id it has in the first,
    // is a job of its own and its block is stored again. A session forked
    // from another sends the messages it copied in this way.
    bind_earlier_session(&handler, &project);
    enqueue_on(
        &handler,
        EARLIER,
        json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]),
    )
    .await;
    extraction_round_on(&handler, EARLIER, relayed_memory).await;
    assert_eq!(
        searchable_memories(&handler, &project),
        [
            pasted_row(PASTED_REPORT),
            pasted_row(PASTED_REPORT),
            pasted_row(PASTED_REPORT)
        ]
    );
}

/// Claims the queued sources of route 7.
async fn claim(handler: &HandlerCore) -> Value {
    let next =
        json!({"method":"memory.capture.next","session_id":"ses","model":"custom-native/model"});
    tool_body(
        handler
            .handle_native_capture_next(test_route(7), &next)
            .await,
    )
}

/// Submits `output` as the extractor's answer to the claimed `work` and
/// returns the answer's state.
async fn submit(handler: &HandlerCore, work: &Value, output: Value) -> Value {
    let submission = json!({"method":"memory.capture.submit","session_id":"ses","lease":work["lease"],"model":work["model"],"output":output.to_string()});
    tool_body(
        handler
            .handle_native_capture_submit(test_route(7), &submission)
            .await,
    )["state"]
        .clone()
}

#[tokio::test]
async fn a_source_stores_its_pasted_block_when_its_extraction_answer_is_accepted() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    enqueue(
        &handler,
        json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]),
    )
    .await;
    // An answer that names no decision for the source is refused for it:
    // the source keeps its place in the queue and nothing is stored.
    let work = claim(&handler).await;
    assert_eq!(work["state"], "work");
    assert_eq!(
        submit(&handler, &work, json!({"version":1,"decisions":[]})).await,
        "processed"
    );
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.pending, status.completed), (1, 0));
    assert_eq!(searchable_memories(&handler, &project), []);
    // A later answer that is accepted, here one with no memory for the
    // source, stores the block.
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0")
        .unwrap();
    let work = claim(&handler).await;
    assert_eq!(work["state"], "work");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions = json!([{"message_id":prompt["messages"][0]["id"],"memories":[]}]);
    assert_eq!(
        submit(&handler, &work, json!({"version":1,"decisions":decisions})).await,
        "processed"
    );
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (1, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)]
    );
}

/// The user configuration base the daemon of the client tests reads under.
const DAEMON_BASE: &str = "/home/user/.config/eidnara/eidnara";

/// A base another client resolved.
const OTHER_BASE: &str = "/home/other/.config/eidnara/eidnara";

/// Another pasted report, of another client.
const OTHER_REPORT: &str = "The nightly export failed on the archive step, the job printed:\n\n```\n03:10:01 archive step started\n03:10:04 permission denied on /srv/archive\n```";

/// Enqueues `messages` through `memory.capture` on `(route, session)`, naming `base` as the
/// client's user configuration base (`user_config_base`), or naming none.
async fn enqueue_naming(
    handler: &HandlerCore,
    (route, session): (u16, &str),
    base: Option<&str>,
    messages: Value,
) {
    let mut request = json!({"method":"memory.capture","session_id":session,"model":"test/model","messages":messages,"pasted_text_reading":"on"});
    if let Some(base) = base {
        request["user_config_base"] = json!(base);
    }
    assert_eq!(
        tool_body(
            handler
                .handle_memory_capture(test_route(route), &request)
                .await
        )["state"],
        "accepted"
    );
}

/// Binds `(route, session)` beside route 7 on the shared capture queue of `project`.
fn bind_client(handler: &HandlerCore, project: &Path, (route, session): (u16, &str)) {
    handler.bind_route(
        test_route(route),
        SessionBinding {
            session: session.to_owned(),
            ..capture_binding(project, "pi")
        },
    );
}

/// The daemon reads the key from the user file under its own configuration base and opens no
/// path a client names. With the key on, a source queued by a request that names that base
/// stores its pasted block. A source queued by a request that names another base, or none where
/// the daemon has one, reads its consent from a file the daemon cannot see: it holds off, and
/// freezes and stores no block, though a client of the daemon's base extracts it in the same
/// batch; its other memories are stored and its job completes. The answer is the request's
/// own, so the daemon's base answers on after them. A request that names the base as no
/// nonempty string is refused.
#[tokio::test]
async fn a_request_that_names_another_base_holds_off_with_the_key_on() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    handler
        .pasted_text
        .check_clients(crate::config::ConfigBaseText::Text(DAEMON_BASE.into()));
    for (field, value) in [
        ("user_config_base", json!(null)),
        ("user_config_base", json!(7)),
        ("user_config_base", json!("")),
        ("pasted_text_reading", json!(null)),
        ("pasted_text_reading", json!(true)),
        ("pasted_text_reading", json!("")),
        ("pasted_text_reading", json!("ON")),
        ("pasted_text_reading", json!("enabled")),
    ] {
        let mut request = json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":[{"id":"m","role":"user","text":"A fact."}]});
        request[field] = value.clone();
        let answer = handler.handle_memory_capture(test_route(7), &request).await;
        assert!(
            matches!(answer, PreparedOutcome::Error { ref code, .. } if code == "invalid_params"),
            "{field} {value}: {answer:?}"
        );
    }
    let report = |id: &str, text: &str| json!([{"id":id,"role":"user","text":text}]);
    enqueue_naming(
        &handler,
        ROUTE_7,
        Some(OTHER_BASE),
        report("native-user-1", OTHER_REPORT),
    )
    .await;
    enqueue_naming(
        &handler,
        ROUTE_7,
        None,
        report("native-user-2", OTHER_REPORT),
    )
    .await;
    enqueue_naming(
        &handler,
        ROUTE_7,
        Some(DAEMON_BASE),
        report("native-user-3", PASTED_REPORT),
    )
    .await;
    extraction_round(&handler, relayed_memory).await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (3, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)],
        "only the source of the daemon's base stores its block"
    );
}

/// Two clients of one daemon with different bases share a capture queue, and their
/// `memory.capture` requests interleave. Each source keeps its own request's answer whichever
/// client extracts it: the client of the daemon's base stores its blocks, the other stores
/// none, and the order of the requests changes nothing. A message the other client sends again
/// under the same job, now naming the daemon's base, keeps the answer it was first queued with.
#[tokio::test]
async fn two_clients_of_one_daemon_with_different_bases_get_their_own_answers() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    handler
        .pasted_text
        .check_clients(crate::config::ConfigBaseText::Text(DAEMON_BASE.into()));
    const OTHER_CLIENT: (u16, &str) = (9, "other-client");
    bind_client(&handler, &project, OTHER_CLIENT);
    let own = |id: &str| json!([{"id":id,"role":"user","text":PASTED_REPORT}]);
    let other = |id: &str| json!([{"id":id,"role":"user","text":OTHER_REPORT}]);
    enqueue_naming(&handler, ROUTE_7, Some(DAEMON_BASE), own("own-1")).await;
    enqueue_naming(&handler, OTHER_CLIENT, Some(OTHER_BASE), other("other-1")).await;
    enqueue_naming(&handler, OTHER_CLIENT, Some(OTHER_BASE), other("other-2")).await;
    enqueue_naming(&handler, ROUTE_7, Some(DAEMON_BASE), own("own-2")).await;
    // A replay of the other client's first message, naming the daemon's base, grants nothing.
    enqueue_naming(&handler, OTHER_CLIENT, Some(DAEMON_BASE), other("other-1")).await;
    // The client of the other base extracts the whole queue.
    extraction_round_on(&handler, OTHER_CLIENT, relayed_memory).await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (4, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT), pasted_row(PASTED_REPORT)],
        "only the sources the client of the daemon's base queued store blocks"
    );
}

/// On Pi the transform's capture checkpoint queues the turn's messages, and the transform
/// request is the request whose answer they hold. A pass that names the daemon's base stores a
/// pasted block; a pass that names another base, or none, stores none, and the plugin's later
/// `memory.capture` of the same message, naming the daemon's base, is a replay that grants
/// nothing.
#[tokio::test]
async fn a_transform_checkpoint_holds_the_answer_of_its_own_request() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    handler
        .pasted_text
        .check_clients(crate::config::ConfigBaseText::Text(DAEMON_BASE.into()));
    for (id, base) in [
        ("native-user-1", Some(DAEMON_BASE)),
        ("native-user-2", Some(OTHER_BASE)),
        ("native-user-3", None),
    ] {
        let messages = [capture_ingress(id, "user", PASTED_REPORT, 1)];
        let mut request = typed_capture_transform_request(&messages);
        request.user_config_base = base.map_or(crate::transform::ClientText::Absent, |base| {
            crate::transform::ClientText::Named(base.to_owned())
        });
        assert_eq!(
            handler
                .checkpoint_transform_sources(
                    Arc::clone(&store),
                    &capture_binding(&project, "pi"),
                    &request,
                    1,
                )
                .await,
            1,
            "{base:?}"
        );
    }
    enqueue_naming(
        &handler,
        ROUTE_7,
        Some(DAEMON_BASE),
        json!([{"id":"native-user-2","role":"user","text":PASTED_REPORT}]),
    )
    .await;
    extraction_round(&handler, relayed_memory).await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (3, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)],
        "only the pass of the daemon's base stores its block"
    );
}

/// A request's base matches the daemon's only as the same text, or as none where the daemon
/// resolved none; a base the daemon cannot represent as text matches nothing. No answer
/// outlives its request: a mismatch leaves the next match a match. A key whose clients are not
/// checked matches every base.
#[test]
fn a_named_base_matches_only_the_same_text_or_none_where_the_daemon_has_none() {
    use crate::config::ConfigBaseText;
    let key = || {
        crate::memory_capture::PastedTextKey::of_switch(
            Arc::new(std::sync::atomic::AtomicBool::new(true)),
            Arc::default(),
        )
    };
    let text = || ConfigBaseText::Text(DAEMON_BASE.into());
    for (own, named, matches) in [
        (text(), Some(DAEMON_BASE), true),
        (text(), Some(OTHER_BASE), false),
        (text(), None, false),
        (ConfigBaseText::None, None, true),
        (ConfigBaseText::None, Some(DAEMON_BASE), false),
        (ConfigBaseText::Unrepresentable, None, false),
        (ConfigBaseText::Unrepresentable, Some(DAEMON_BASE), false),
    ] {
        let checked = key();
        checked.check_clients(own.clone());
        assert_eq!(checked.names_own_base(named), matches, "{own:?} {named:?}");
        assert!(!checked.names_own_base(Some("/elsewhere/eidnara/eidnara")));
        assert_eq!(
            checked.names_own_base(named),
            matches,
            "{own:?} {named:?} again"
        );
    }
    for named in [Some(DAEMON_BASE), None] {
        assert!(key().names_own_base(named), "{named:?}");
    }
}

/// The key a daemon builds from its own `XDG_CONFIG_HOME` and `HOME`, with a user file there
/// that says on: the key reads on, and a request that names that base,
/// `<XDG_CONFIG_HOME>/eidnara/eidnara` as the plugins join it, matches it. A request that names
/// another base or none answers off while the file says on. The daemon's base still matches
/// after them, and the key still reads on.
#[test]
fn a_base_other_than_the_daemons_reads_off_with_a_user_file_that_says_on() {
    let home = tempfile::tempdir().unwrap();
    let directory = home.path().join("eidnara");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
        directory.join("eidnara.jsonc"),
        r#"{ "memory": { "pasted_text": { "enabled": true } } }"#,
    )
    .unwrap();
    let base = home.path().to_str().unwrap().to_owned();
    let named = format!("{base}/eidnara/eidnara");
    let key = crate::memory_capture::PastedTextKey::of_user_tier(move || {
        (Some(base.clone().into()), Some("/elsewhere".into()))
    });
    assert_eq!(
        key.ask_until(Instant::now() + Duration::from_secs(5)),
        Some(true)
    );
    assert!(key.names_own_base(Some(&named)));
    assert!(!key.names_own_base(Some(OTHER_BASE)));
    assert!(
        !key.answers_on(key.names_own_base(Some(OTHER_BASE))),
        "the file still says on"
    );
    assert!(!key.answers_on(key.names_own_base(None)));
    assert!(key.names_own_base(Some(&named)));
    assert_eq!(
        key.ask_until(Instant::now() + Duration::from_secs(5)),
        Some(true)
    );
}

/// A publication reads its plan's targets within its own deadline. With every Kernel reader
/// taken, the publication of a plan that replaces a stored memory ends at its deadline and
/// keeps the plan and its dispatch count as they were, with the capture commit gate free, while
/// the readers are still taken. Once they are free, the next publication commits the
/// replacement.
#[tokio::test]
async fn a_publication_reads_its_targets_within_its_deadline() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(false).await;
    let rule = |text: &str| json!([{"category":"PROJECT_RULES","content":text,"quote":text,"speaker":"user","lifetime":"lasting"}]);
    capture_round(
        &handler,
        json!([{"id":"native-user-1","role":"user","text":"We deploy on Fridays."}]),
        |_| rule("We deploy on Fridays."),
    )
    .await;
    assert_eq!(
        searchable_memories(&handler, &project).len(),
        1,
        "the first rule is stored"
    );
    // The correction replaces the stored rule, and with no time to commit its plan is frozen.
    capture_waits(&handler, Duration::ZERO);
    enqueue(
        &handler,
        json!([{"id":"native-user-2","role":"user","text":"We deploy on Thursdays now."}]),
    )
    .await;
    let work = claim(&handler).await;
    assert_eq!(work["state"], "work");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let stored = prompt["existing_memories"][0]["id"].clone();
    assert!(stored.is_string(), "{prompt}");
    let mut replacement = rule("We deploy on Thursdays now.");
    replacement[0]["replaces"] = stored;
    let decisions = json!([{"message_id":prompt["messages"][0]["id"],"memories":replacement}]);
    assert_eq!(
        submit(&handler, &work, json!({"version":1,"decisions":decisions})).await,
        "processed"
    );
    let before = frozen_plans(&store);
    assert_eq!(before.len(), 1);
    assert!(before[0].contains("\"replaces\""), "{}", before[0]);
    let attempts = || -> u32 {
        store
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT attempts FROM memory_capture_jobs WHERE prepared_json IS NOT NULL",
                    [],
                    |row| row.get::<_, u32>(0),
                )
            })
            .unwrap()
    };
    let dispatched = attempts();
    let kernel = handler.kernel.kernel_store().unwrap();
    let held = Arc::new(std::sync::Barrier::new(2));
    let (release, released) = std::sync::mpsc::channel::<()>();
    let readers = {
        let held = Arc::clone(&held);
        std::thread::spawn(move || {
            kernel.with_readers_held_for_test(|| {
                held.wait();
                let _ = released.recv_timeout(Duration::from_secs(30));
            });
        })
    };
    held.wait();
    capture_waits(&handler, Duration::from_millis(300));
    tokio::time::timeout(Duration::from_secs(10), drain_plans(&handler, &store))
        .await
        .expect("the publication ends at its deadline while the readers are taken");
    assert_eq!(frozen_plans(&store), before, "the plan is kept as it was");
    assert_eq!(attempts(), dispatched, "no dispatch drawn");
    assert!(
        handler.capture_commit_gate.try_lock().is_ok(),
        "the gate is free while the readers are taken"
    );
    release.send(()).unwrap();
    readers.join().unwrap();
    capture_waits(&handler, Duration::from_secs(3));
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    assert_eq!(frozen_plans(&store), Vec::<String>::new());
    let texts: Vec<String> = searchable_memories(&handler, &project)
        .into_iter()
        .map(|(_, _, text)| text)
        .collect();
    assert!(
        texts.iter().any(|text| text.contains("Thursdays")),
        "{texts:?}"
    );
    assert!(
        !texts.iter().any(|text| text.contains("Fridays")),
        "the replaced rule is gone: {texts:?}"
    );
}

/// A key holds the answers of the sources the requests queued, by capture project and job: a
/// source the store already held keeps its first answer; an answer of off replaces an earlier
/// on for the same source, as for a source queued again after a session deletion swept it; a
/// published or abandoned source's answer is settled; a deleted session's answers go; and past
/// the bound the oldest answer is forgotten and its source holds off.
#[test]
fn a_key_holds_each_sources_latest_answer_within_its_bound() {
    let key = crate::memory_capture::PastedTextKey::of_switch(
        Arc::new(std::sync::atomic::AtomicBool::new(true)),
        Arc::default(),
    );
    let queued =
        |job: &str, replayed: bool| memory_store::memory_capture::CaptureEnqueue::Accepted {
            job_id: job.to_owned(),
            replayed,
        };
    key.hold_enqueued("project", "ses", &queued("job-1", false), true);
    assert!(key.holds_on("project", "job-1"));
    assert!(!key.holds_on("another-project", "job-1"));
    key.hold_enqueued("project", "ses", &queued("job-1", true), false);
    assert!(
        key.holds_on("project", "job-1"),
        "a replay grants and takes nothing"
    );
    key.hold_enqueued("project", "ses", &queued("job-1", false), false);
    assert!(
        !key.holds_on("project", "job-1"),
        "a fresh off replaces the on"
    );
    key.hold_enqueued("project", "ses", &queued("job-2", true), true);
    assert!(!key.holds_on("project", "job-2"), "a replay grants nothing");
    key.hold_enqueued("project", "ses", &queued("job-1", false), true);
    key.settle("project", "job-1");
    assert!(!key.holds_on("project", "job-1"), "settled");
    key.hold_enqueued("project", "ses", &queued("job-1", false), true);
    key.hold_enqueued("project", "other", &queued("job-3", false), true);
    key.forget_session("ses");
    assert!(
        !key.holds_on("project", "job-1"),
        "the deleted session's answer goes"
    );
    assert!(key.holds_on("project", "job-3"), "another session's stays");
    key.settle("project", "job-3");
    let bound = crate::memory_capture::PASTED_TEXT_HELD_ANSWERS;
    assert_eq!(bound, 16_384, "twice the queue's limit of pending sources");
    for job in 0..=bound {
        key.hold_enqueued(
            "project",
            "ses",
            &queued(&format!("job-{job}"), false),
            true,
        );
    }
    assert!(!key.holds_on("project", "job-0"), "the oldest is forgotten");
    assert!(key.holds_on("project", "job-1"));
    assert!(key.holds_on("project", &format!("job-{bound}")));
    // A settled source frees its place: the next answer forgets no live one.
    key.settle("project", "job-5");
    key.hold_enqueued("project", "ses", &queued("job-new", false), true);
    assert!(key.holds_on("project", "job-1"), "no live answer evicted");
}

/// A transform request's `user_config_base` and `pasted_text_reading` are compared on the
/// request and go no further: a pass that names a base and a reading of a mebibyte each
/// publishes a ready snapshot that holds neither and is charged as one without them.
#[tokio::test]
async fn a_transform_pass_keeps_no_named_base_past_the_request() {
    let (handler, _store, _dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let session = "ses";
    let mut request = serde_json::to_value(native_cache_request(
        session,
        vec![ck("base-1", 1, "one")],
        vec![json!({
            "info": { "id": "base-1", "role": "user" },
            "parts": [{ "type": "text", "text": "one" }],
        })],
    ))
    .unwrap();
    let base = format!("/{}/eidnara/eidnara", "b".repeat(1024 * 1024));
    request["user_config_base"] = json!(base);
    request["pasted_text_reading"] = json!("o".repeat(1024 * 1024));
    let answer = call_transform_request(&handler, request).await;
    assert_eq!(answer["status"], "ok", "{answer}");
    let lease = match handler.transform_snapshots.lock().unwrap().get(session) {
        TransformSnapshotLookup::Ready(lease) => lease,
        _ => panic!("the accepted pass must publish a ready snapshot"),
    };
    assert_eq!(
        lease.request.user_config_base,
        crate::transform::ClientText::Absent
    );
    assert_eq!(
        lease.request.pasted_text_reading,
        crate::transform::ClientText::Absent
    );
    assert!(
        lease._charge.retained_bytes < 64 * 1024,
        "{}",
        lease._charge.retained_bytes
    );
}

/// The lookup of a source's answer and the freeze it decides run under the capture commit gate,
/// which a session deletion and every enqueue also take, so neither can change the queued
/// source between the two. A published plan's answer is settled.
#[tokio::test]
async fn the_answer_lookup_and_the_freeze_hold_the_capture_commit_gate() {
    let (handler, _state, _store, _dir, project) = pasted_text_handler(true).await;
    let gate = Arc::clone(&handler.capture_commit_gate);
    let lookups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unfenced = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    {
        let (lookups, unfenced) = (Arc::clone(&lookups), Arc::clone(&unfenced));
        handler.pasted_text.after_lookup_for_test(move || {
            lookups.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if gate.try_lock().is_ok() {
                unfenced.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
        });
    }
    let accepted = tool_body(
        handler
            .handle_memory_capture(
                test_route(7),
                &json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":[{"id":"native-user-1","role":"user","text":PASTED_REPORT}],"pasted_text_reading":"on"}),
            )
            .await,
    );
    let job = accepted["jobs"][0].as_str().unwrap().to_owned();
    let key = capture_key(&project);
    assert!(handler.pasted_text.holds_on(&key, &job));
    lookups.store(0, std::sync::atomic::Ordering::SeqCst);
    unfenced.store(0, std::sync::atomic::Ordering::SeqCst);
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(lookups.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(
        unfenced.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "the lookup ran without the gate"
    );
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)]
    );
    assert!(
        !handler.pasted_text.holds_on(&key, &job),
        "the published source's answer is settled"
    );
}

/// A session deletion forgets the pasted-text answers of the sources it swept, and a source
/// of the same message queued again afterwards takes its own request's answer: queued again
/// with the key off, it stores no pasted block.
#[tokio::test]
async fn a_deleted_source_queued_again_takes_its_new_requests_answer() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let report = json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]);
    let request = json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":report,"pasted_text_reading":"on"});
    let accepted = tool_body(handler.handle_memory_capture(test_route(7), &request).await);
    let job = accepted["jobs"][0].as_str().unwrap().to_owned();
    let key = capture_key(&project);
    assert!(handler.pasted_text.holds_on(&key, &job));
    let deleted = handler
        .core
        .handle_session_delete_value(
            test_route(7),
            &json!({"method":"session.delete","session_id":"ses"}),
        )
        .await;
    assert!(!matches!(deleted, PreparedOutcome::Error { .. }));
    assert!(
        !handler.pasted_text.holds_on(&key, &job),
        "the deletion forgets the answer"
    );
    set_pasted_text(&handler, false);
    bind_project(&handler, &project);
    let again = tool_body(handler.handle_memory_capture(test_route(7), &request).await);
    assert_eq!(again["state"], "accepted", "{again}");
    assert_eq!(
        again["jobs"][0].as_str(),
        Some(job.as_str()),
        "the same job id"
    );
    extraction_round(&handler, relayed_memory).await;
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!(status.failed, 0);
    assert_eq!(searchable_memories(&handler, &project), []);
}

/// A source the queue abandons after its model failures freezes nothing, so its pasted-text
/// answer goes with it.
#[tokio::test]
async fn an_abandoned_source_settles_its_answer() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let accepted = tool_body(
        handler
            .handle_memory_capture(
                test_route(7),
                &json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":[{"id":"native-user-1","role":"user","text":PASTED_REPORT}],"pasted_text_reading":"on"}),
            )
            .await,
    );
    let job = accepted["jobs"][0].as_str().unwrap().to_owned();
    let key = capture_key(&project);
    for _ in 0..=memory_store::memory_capture::MAX_CAPTURE_ATTEMPTS {
        if store.memory_capture_status(&key).unwrap().pending == 0 {
            break;
        }
        assert!(
            handler.pasted_text.holds_on(&key, &job),
            "held until abandoned"
        );
        store
            .execute_tag_sql_for_test(
                "UPDATE memory_capture_jobs SET retry_at_ms=0, paused_until_ms=0",
            )
            .unwrap();
        let work = claim(&handler).await;
        assert_eq!(work["state"], "work", "{work}");
        let submission = json!({"method":"memory.capture.submit","session_id":"ses","lease":work["lease"],"error":"model_failed"});
        let answer = tool_body(
            handler
                .handle_native_capture_submit(test_route(7), &submission)
                .await,
        );
        assert_eq!(answer["state"], "pending", "{answer}");
    }
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!((status.pending, status.failed), (0, 1), "abandoned");
    assert!(!handler.pasted_text.holds_on(&key, &job));
}

/// A plan of version 3, frozen by an earlier build that asked the key again when it published,
/// carries no consent of the request that queued its source: this build writes its other
/// memories, under the ids a build with the key off gives them, and none of its pasted blocks,
/// though the key is on. The same plan committed and held before its completion replays its
/// receipt, which writes nothing again. A plan of this build's version, the control, stores its
/// block.
#[tokio::test]
async fn a_plan_an_earlier_build_froze_publishes_no_pasted_block() {
    let source = || json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]);
    let shared = tempfile::tempdir().unwrap();
    let project = shared.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let (control, _state, _store, _dir, _) = pasted_text_handler(false).await;
    bind_project(&control, &project);
    capture_round(&control, source(), report_sentence).await;
    let expected = searchable_rows(&control, &project);
    assert_eq!(expected.len(), 1, "{expected:?}");
    let legacy = |store: &MemoryStore| {
        store
            .execute_tag_sql_for_test(
                "UPDATE memory_capture_jobs SET prepared_json=replace(prepared_json,'\"version\":4,','\"version\":3,') WHERE prepared_json IS NOT NULL",
            )
            .unwrap();
        let plans = frozen_plans(store);
        assert_eq!(plans.len(), 1);
        assert!(plans[0].starts_with("{\"version\":3,"), "{}", plans[0]);
        assert!(plans[0].contains("PASTED_TEXT"), "{}", plans[0]);
    };
    // A legacy plan published by this build.
    let (handler, _state, store, _dir, _) = pasted_text_handler(true).await;
    bind_project(&handler, &project);
    capture_waits(&handler, Duration::ZERO);
    capture_round(&handler, source(), report_sentence).await;
    legacy(&store);
    capture_waits(&handler, Duration::from_secs(3));
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    assert_eq!(frozen_plans(&store), Vec::<String>::new());
    assert_eq!(searchable_rows(&handler, &project), expected);
    // A legacy plan committed and held before its completion replays its receipt.
    let shared = tempfile::tempdir().unwrap();
    let project = shared.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let (handler, _state, store, _dir, _) = pasted_text_handler(true).await;
    bind_project(&handler, &project);
    capture_waits(&handler, Duration::ZERO);
    capture_round(&handler, source(), report_sentence).await;
    legacy(&store);
    store
        .execute_tag_sql_for_test(
            "CREATE TRIGGER hold_plans BEFORE UPDATE ON memory_capture_jobs
             WHEN NEW.commit_seq IS NOT NULL BEGIN SELECT RAISE(ABORT,'held'); END",
        )
        .unwrap();
    capture_waits(&handler, Duration::from_secs(3));
    drain_plans(&handler, &store).await;
    let committed = searchable_memories(&handler, &project);
    assert_eq!(committed.len(), 1, "{committed:?}");
    assert_eq!(committed[0].2, format!("User stated: {LEAD_IN}"));
    assert_eq!(frozen_plans(&store).len(), 1, "the completion is held");
    store
        .execute_tag_sql_for_test("DROP TRIGGER hold_plans")
        .unwrap();
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    assert_eq!(frozen_plans(&store), Vec::<String>::new());
    assert_eq!(searchable_memories(&handler, &project), committed);
    // The control: a plan of this build's version stores its block.
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    capture_waits(&handler, Duration::ZERO);
    capture_round(&handler, source(), report_sentence).await;
    assert!(frozen_plans(&store)[0].starts_with("{\"version\":4,"));
    capture_waits(&handler, Duration::from_secs(3));
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    let rows = searchable_rows(&handler, &project);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.iter().any(|row| row.1 == "PASTED_TEXT"));
}

/// The base a Pi transform request names travels in its wire body to the capture checkpoint of
/// the pass: through the transform route, a pass whose body names the daemon's base stores its
/// report's pasted block, and a pass whose body names another base, or none, stores none,
/// though the key is on.
#[tokio::test]
async fn a_transform_body_naming_the_daemons_base_stores_its_block_through_the_route() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    handler
        .pasted_text
        .check_clients(crate::config::ConfigBaseText::Text(DAEMON_BASE.into()));
    let key = capture_key(&project);
    let mut window = Vec::new();
    for (ordinal, base) in [Some(DAEMON_BASE), Some(OTHER_BASE), None]
        .into_iter()
        .enumerate()
    {
        let text = if ordinal == 0 {
            PASTED_REPORT
        } else {
            OTHER_REPORT
        };
        window.push(capture_ingress(
            &format!("native-user-{ordinal}"),
            "user",
            text,
            ordinal as u64 + 1,
        ));
        let mut body = serde_json::to_value(typed_capture_transform_request(&window)).unwrap();
        assert!(body.get("user_config_base").is_none());
        // The client's own reading is on, so the base decides.
        body["pasted_text_reading"] = json!("on");
        if let Some(base) = base {
            body["user_config_base"] = json!(base);
        }
        let answer = call_transform_request(&handler, body).await;
        assert_eq!(answer["status"], "ok", "{answer}");
        let until = Instant::now() + Duration::from_secs(30);
        while store.memory_capture_status(&key).unwrap().pending < ordinal as i64 + 1 {
            assert!(Instant::now() < until, "the checkpoint runs");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
    extraction_round(&handler, relayed_memory).await;
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!((status.completed, status.failed), (3, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)],
        "only the pass that named the daemon's base stores its block"
    );
}

/// A transform body whose `user_config_base` is present and is no nonempty string, `null`
/// included, matches no base of the daemon's, so its sources hold off: on a daemon that resolved
/// no base, where a body that omits the field names none and stores its block, a malformed
/// field stores none, though the key is on and each pass is served.
#[tokio::test]
async fn a_malformed_transform_base_matches_no_daemon_base() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    handler
        .pasted_text
        .check_clients(crate::config::ConfigBaseText::None);
    let key = capture_key(&project);
    let mut window = Vec::new();
    let named = [
        None,
        Some(json!(null)),
        Some(json!("")),
        Some(json!(7)),
        Some(json!({ "base": DAEMON_BASE })),
    ];
    for (ordinal, base) in named.into_iter().enumerate() {
        let text = if ordinal == 0 {
            PASTED_REPORT
        } else {
            OTHER_REPORT
        };
        window.push(capture_ingress(
            &format!("native-user-{ordinal}"),
            "user",
            text,
            ordinal as u64 + 1,
        ));
        let mut body = serde_json::to_value(typed_capture_transform_request(&window)).unwrap();
        assert!(body.get("user_config_base").is_none());
        body["pasted_text_reading"] = json!("on");
        if let Some(base) = base {
            body["user_config_base"] = base;
        }
        let answer = call_transform_request(&handler, body).await;
        assert_eq!(answer["status"], "ok", "{answer}");
        let until = Instant::now() + Duration::from_secs(30);
        while store.memory_capture_status(&key).unwrap().pending < ordinal as i64 + 1 {
            assert!(Instant::now() < until, "the checkpoint runs");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
    extraction_round(&handler, relayed_memory).await;
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!((status.completed, status.failed), (5, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)],
        "only the pass that omitted the field stores its block"
    );
}

/// A Pi transform row holds its request's pasted-text answer only when the plugin typed it as
/// the stored session entry's message (`type: "message"`). In one pass that names the daemon's
/// base with the key on, the typed row's report stores its block and a bare row's report, text
/// a context handler may have changed, stores none; the bare row's ordinary extraction runs as
/// the typed row's does. A later pass that sends the same window with both rows typed grants
/// the bare row's source nothing: it is queued already and keeps its off answer.
#[tokio::test]
async fn a_bare_pi_transform_row_holds_off_and_a_typed_one_holds_its_requests_answer() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    handler
        .pasted_text
        .check_clients(crate::config::ConfigBaseText::Text(DAEMON_BASE.into()));
    let key = capture_key(&project);
    let window = [
        capture_ingress("native-user-typed", "user", PASTED_REPORT, 1),
        capture_ingress("native-user-bare", "user", OTHER_REPORT, 2),
    ];
    let mut request = typed_capture_transform_request(&window);
    let rows = request.native_messages.as_mut().unwrap();
    let mut bare = (*rows[1]).clone();
    let bare_row = bare.as_object_mut().unwrap();
    bare_row.remove("type");
    bare_row.remove("parentId");
    rows[1] = Arc::new(bare);
    let mut body = serde_json::to_value(&request).unwrap();
    body["user_config_base"] = json!(DAEMON_BASE);
    body["pasted_text_reading"] = json!("on");
    let answer = call_transform_request(&handler, body).await;
    assert_eq!(answer["status"], "ok", "{answer}");
    let until = Instant::now() + Duration::from_secs(30);
    while store.memory_capture_status(&key).unwrap().pending < 2 {
        assert!(Instant::now() < until, "the checkpoint runs");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    // The next pass sends the same window with both rows typed: the bare row's source is
    // queued already and keeps its off answer.
    let mut again = serde_json::to_value(typed_capture_transform_request(&window)).unwrap();
    again["user_config_base"] = json!(DAEMON_BASE);
    again["pasted_text_reading"] = json!("on");
    let answer = call_transform_request(&handler, again).await;
    assert_eq!(answer["status"], "ok", "{answer}");
    extraction_round(&handler, relayed_memory).await;
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!((status.completed, status.failed), (2, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)],
        "only the typed row stores its block"
    );
}

/// The capture commit gate is held from the lookup of a source's answer to the end of the
/// freeze it decides: a session deletion and the same message queued again with the key off,
/// started between the lookup and the freeze, wait for the freeze. The deletion then sweeps
/// the plan frozen into the earlier source, the source queued again holds off, and no pasted
/// block is stored; with the gate released after the lookup, the freeze would write the earlier
/// answer's block into the source queued again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deletion_and_a_requeue_between_the_lookup_and_the_freeze_wait_for_the_freeze() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let report = json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]);
    let request = json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":report,"pasted_text_reading":"on"});
    enqueue(&handler, report.clone()).await;
    // With no time to commit, the submission freezes and publishes nothing.
    capture_waits(&handler, Duration::ZERO);
    let core = Arc::clone(&handler.core);
    let racer: Arc<Mutex<Option<std::thread::JoinHandle<()>>>> = Arc::default();
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let finished_early = Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let (racer, fired, finished_early) = (
            Arc::clone(&racer),
            Arc::clone(&fired),
            Arc::clone(&finished_early),
        );
        let project = project.clone();
        handler.pasted_text.after_lookup_for_test(move || {
            if fired.swap(true, std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            let (done, finished) = std::sync::mpsc::channel();
            let (core, request, project) = (Arc::clone(&core), request.clone(), project.clone());
            let thread = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let deleted = core
                        .handle_session_delete_value(
                            test_route(7),
                            &json!({"method":"session.delete","session_id":"ses"}),
                        )
                        .await;
                    assert!(!matches!(deleted, PreparedOutcome::Error { .. }));
                    set_pasted_text(&core, false);
                    bind_project(&core, &project);
                    let again =
                        tool_body(core.handle_memory_capture(test_route(7), &request).await);
                    assert_eq!(again["state"], "accepted", "{again}");
                });
                let _ = done.send(());
            });
            // The deletion waits for the gate this freeze holds; with no gate it ends at once.
            if finished.recv_timeout(Duration::from_millis(300)).is_ok() {
                finished_early.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            *racer.lock().unwrap() = Some(thread);
        });
    }
    extraction_round(&handler, report_sentence).await;
    assert!(
        fired.load(std::sync::atomic::Ordering::SeqCst),
        "the lookup ran"
    );
    let thread = racer
        .lock()
        .unwrap()
        .take()
        .expect("the racing deletion started");
    thread.join().unwrap();
    assert!(
        !finished_early.load(std::sync::atomic::Ordering::SeqCst),
        "the deletion and the requeue ran between the lookup and the freeze"
    );
    assert_eq!(
        frozen_plans(&store),
        Vec::<String>::new(),
        "the deletion swept the earlier freeze, and the source queued again holds no plan"
    );
    capture_waits(&handler, Duration::from_secs(3));
    extraction_round(&handler, report_sentence).await;
    let rows = searchable_rows(&handler, &project);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].3, format!("User stated: {LEAD_IN}"));
}

/// Only the freeze of a source with pasted blocks takes the capture commit gate, and it waits
/// for it no later than the submission's freeze deadline. While another holder keeps the gate,
/// a source without a pasted block freezes and the submission returns; the source with one is
/// left unfrozen, with no failure recorded, and once the gate is free its next extraction
/// freezes and stores its block.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_freeze_waits_for_the_capture_gate_only_for_a_source_with_pasted_blocks() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    enqueue(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":RELAYED},
            {"id":"native-user-2","role":"user","text":PASTED_REPORT},
        ]),
    )
    .await;
    // No time to publish, so the round only freezes.
    capture_waits(&handler, Duration::ZERO);
    let gate = Arc::clone(&handler.capture_commit_gate);
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (holding, holds) = std::sync::mpsc::channel();
    let holder = std::thread::spawn(move || {
        let _held = gate.lock().unwrap();
        holding.send(()).unwrap();
        let _ = released.recv();
    });
    holds.recv().unwrap();
    tokio::time::timeout(
        Duration::from_secs(30),
        extraction_round(&handler, relayed_memory),
    )
    .await
    .expect("the submission waits for the gate no later than its freeze deadline");
    let plans = frozen_plans(&store);
    assert_eq!(plans.len(), 1, "{plans:?}");
    assert!(!plans[0].contains("PASTED_TEXT"), "{}", plans[0]);
    let key = capture_key(&project);
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!(
        status.failed, 0,
        "a gate wait that ended records no failure"
    );
    release.send(()).unwrap();
    holder.join().unwrap();
    // The next claim publishes the frozen plan and hands out the unfrozen source again.
    capture_waits(&handler, Duration::from_secs(3));
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0")
        .unwrap();
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(
        searchable_memories(&handler, &project),
        [labeled_row(RELAYED), pasted_row(PASTED_REPORT)]
    );
}

/// A panic while a freeze holds the capture commit gate is caught, the gate is released on the
/// submitting thread and the panic goes on, so the submission fails and the gate is not
/// poisoned: a later enqueue and extraction on the same handler store their block.
#[tokio::test]
async fn a_panic_in_a_fenced_freeze_leaves_the_capture_gate_usable() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let fired = Arc::clone(&fired);
        handler.pasted_text.after_lookup_for_test(move || {
            if !fired.swap(true, std::sync::atomic::Ordering::SeqCst) {
                panic!("an injected failure of the fenced freeze");
            }
        });
    }
    enqueue(
        &handler,
        json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]),
    )
    .await;
    let work = claim(&handler).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions = json!([{"message_id":prompt["messages"][0]["id"],"memories":[]}]);
    assert_eq!(
        submit(&handler, &work, json!({"version":1,"decisions":decisions})).await,
        "store_failed"
    );
    assert!(fired.load(std::sync::atomic::Ordering::SeqCst));
    assert!(
        handler.capture_commit_gate.try_lock().is_ok(),
        "the gate is released and not poisoned"
    );
    enqueue(
        &handler,
        json!([{"id":"native-user-2","role":"user","text":OTHER_REPORT}]),
    )
    .await;
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0")
        .unwrap();
    extraction_round(&handler, relayed_memory).await;
    let rows = searchable_memories(&handler, &project);
    assert!(rows.contains(&pasted_row(OTHER_REPORT)), "{rows:?}");
}

/// The failure that abandons a source and the settle of its pasted-text answer run under one
/// hold of the capture commit gate. A session deletion and the same message queued again with
/// the key on, started between the two, wait for the settle, so the settle forgets the
/// abandoned source's answer and not the one the source queued again holds, and that source
/// stores its block. With the settle outside the gate, it would forget the new answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deletion_and_a_requeue_between_an_abandonment_and_its_settle_wait_for_the_settle() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let report = json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]);
    let request = json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":report,"pasted_text_reading":"on"});
    let accepted = tool_body(handler.handle_memory_capture(test_route(7), &request).await);
    let job = accepted["jobs"][0].as_str().unwrap().to_owned();
    let key = capture_key(&project);
    let core = Arc::clone(&handler.core);
    let racer: Arc<Mutex<Option<std::thread::JoinHandle<()>>>> = Arc::default();
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let finished_early = Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let (racer, fired, finished_early) = (
            Arc::clone(&racer),
            Arc::clone(&fired),
            Arc::clone(&finished_early),
        );
        let (request, project) = (request.clone(), project.clone());
        handler.pasted_text.before_settle_for_test(move || {
            if fired.swap(true, std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            let (done, finished) = std::sync::mpsc::channel();
            let (core, request, project) = (Arc::clone(&core), request.clone(), project.clone());
            let thread = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let deleted = core
                        .handle_session_delete_value(
                            test_route(7),
                            &json!({"method":"session.delete","session_id":"ses"}),
                        )
                        .await;
                    assert!(!matches!(deleted, PreparedOutcome::Error { .. }));
                    bind_project(&core, &project);
                    let again =
                        tool_body(core.handle_memory_capture(test_route(7), &request).await);
                    assert_eq!(again["state"], "accepted", "{again}");
                });
                let _ = done.send(());
            });
            // The deletion waits for the gate the abandonment holds; with no gate it ends at
            // once.
            if finished.recv_timeout(Duration::from_millis(300)).is_ok() {
                finished_early.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            *racer.lock().unwrap() = Some(thread);
        });
    }
    for _ in 0..=memory_store::memory_capture::MAX_CAPTURE_ATTEMPTS {
        if fired.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        store
            .execute_tag_sql_for_test(
                "UPDATE memory_capture_jobs SET retry_at_ms=0, paused_until_ms=0",
            )
            .unwrap();
        let work = claim(&handler).await;
        assert_eq!(work["state"], "work", "{work}");
        let submission = json!({"method":"memory.capture.submit","session_id":"ses","lease":work["lease"],"error":"model_failed"});
        let answer = tool_body(
            handler
                .handle_native_capture_submit(test_route(7), &submission)
                .await,
        );
        assert_eq!(answer["state"], "pending", "{answer}");
    }
    assert!(
        fired.load(std::sync::atomic::Ordering::SeqCst),
        "the source was abandoned"
    );
    let thread = racer
        .lock()
        .unwrap()
        .take()
        .expect("the racing deletion started");
    thread.join().unwrap();
    assert!(
        !finished_early.load(std::sync::atomic::Ordering::SeqCst),
        "the deletion and the requeue ran between the abandonment and its settle"
    );
    assert!(
        handler.pasted_text.holds_on(&key, &job),
        "the source queued again keeps its answer"
    );
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0, paused_until_ms=0")
        .unwrap();
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(PASTED_REPORT)]
    );
}

/// A third pasted report, for tests that need three distinct sources with blocks.
const THIRD_REPORT: &str = "The deploy hook timed out on the cache warmup, this is its tail:\n\n```\n22:41:07 warming 120 keys\n22:41:37 hook timed out after 30s\n```";

/// Enqueues `messages` through `memory.capture` on route 7, sending `reading` as the client's
/// own reading of the key (`pasted_text_reading`), or sending none.
async fn enqueue_reading(handler: &HandlerCore, reading: Option<&str>, messages: Value) {
    let mut request = json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":messages});
    if let Some(reading) = reading {
        request["pasted_text_reading"] = json!(reading);
    }
    assert_eq!(
        tool_body(handler.handle_memory_capture(test_route(7), &request).await)["state"],
        "accepted"
    );
}

/// The PASTED_TEXT rows the project serves for explicit search.
fn pasted_rows(handler: &HandlerCore, project: &Path) -> Vec<String> {
    searchable_memories(handler, project)
        .into_iter()
        .filter(|(kind, _, _)| kind == "PASTED_TEXT")
        .map(|(_, _, text)| text)
        .collect()
}

/// The client's own reading of the key can only restrict the daemon's: with the daemon's key
/// on, a source stores its block only when its request's client reads on. A client that reads
/// off, one that sends no reading, and one that reads an opt-out each hold off, through
/// `memory.capture` and through the transform route alike, so a client whose own file, in its
/// own view, says off is not overridden by the file the daemon reads.
#[tokio::test]
async fn a_clients_own_reading_can_only_restrict_the_daemons() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let key = capture_key(&project);
    let report = |id: &str, text: &str| json!([{"id":id,"role":"user","text":text}]);
    enqueue_reading(&handler, Some("off"), report("capture-off", OTHER_REPORT)).await;
    enqueue_reading(&handler, None, report("capture-none", THIRD_REPORT)).await;
    // Through the transform route: a pass whose body sends no reading, then one that reads off.
    let mut window = Vec::new();
    for (ordinal, reading) in [None, Some("off")].into_iter().enumerate() {
        window.push(capture_ingress(
            &format!("transform-{ordinal}"),
            "user",
            [OTHER_REPORT, THIRD_REPORT][ordinal],
            ordinal as u64 + 1,
        ));
        let mut body = serde_json::to_value(typed_capture_transform_request(&window)).unwrap();
        assert!(body.get("pasted_text_reading").is_none());
        if let Some(reading) = reading {
            body["pasted_text_reading"] = json!(reading);
        }
        let answer = call_transform_request(&handler, body).await;
        assert_eq!(answer["status"], "ok", "{answer}");
        let until = Instant::now() + Duration::from_secs(30);
        while store.memory_capture_status(&key).unwrap().pending < ordinal as i64 + 3 {
            assert!(Instant::now() < until, "the checkpoint runs");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
    // The control: a client that reads on.
    enqueue_reading(&handler, Some("on"), report("capture-on", PASTED_REPORT)).await;
    extraction_round(&handler, relayed_memory).await;
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!((status.completed, status.failed), (5, 0));
    assert_eq!(
        pasted_rows(&handler, &project),
        [pasted_row(PASTED_REPORT).2],
        "only the source whose client read on stores its block"
    );
}

/// The user's affirmative opt-out retires the pasted blocks capture stored, and an off that
/// comes from a doubt retires nothing. A block is stored with both readings on. A client that
/// reads off, one that sends no reading, and the daemon's own key read off (here the test
/// key, whose off is no clean `false`) each leave it stored. A client that reads an opt-out
/// retires it, as a deletion retires a memory, with the capture commit gate released, and its
/// own source holds off. A later request that reads on again stores its block anew.
#[tokio::test]
async fn an_opt_out_retires_the_stored_blocks_a_doubt_retires_none_and_a_later_on_stores_anew() {
    let (handler, _state, _store, _dir, project) = pasted_text_handler(true).await;
    let report = |id: &str, text: &str| json!([{"id":id,"role":"user","text":text}]);
    enqueue_reading(&handler, Some("on"), report("first", PASTED_REPORT)).await;
    extraction_round(&handler, relayed_memory).await;
    let stored = pasted_row(PASTED_REPORT).2;
    assert_eq!(
        pasted_rows(&handler, &project),
        std::slice::from_ref(&stored)
    );
    // Doubts.
    enqueue_reading(
        &handler,
        Some("off"),
        report("doubt-1", "The first doubt holds no block."),
    )
    .await;
    enqueue_reading(
        &handler,
        None,
        report("doubt-2", "The second doubt holds no block."),
    )
    .await;
    set_pasted_text(&handler, false);
    enqueue_reading(
        &handler,
        Some("on"),
        report("doubt-3", "The third doubt holds no block."),
    )
    .await;
    set_pasted_text(&handler, true);
    assert_eq!(
        pasted_rows(&handler, &project),
        std::slice::from_ref(&stored),
        "an off from a doubt retires nothing"
    );
    // The opt-out.
    let ids: Vec<String> = searchable_rows(&handler, &project)
        .into_iter()
        .filter(|(_, kind, _, _)| kind == "PASTED_TEXT")
        .map(|(id, ..)| id)
        .collect();
    assert_eq!(ids.len(), 1);
    // The purge runs once the capture commit gate is released.
    let purges_with_the_gate_free = Arc::new(Mutex::new(Vec::new()));
    {
        let (gate, seen) = (
            Arc::clone(&handler.capture_commit_gate),
            Arc::clone(&purges_with_the_gate_free),
        );
        handler.pasted_text.before_purge_for_test(move || {
            seen.lock().unwrap().push(gate.try_lock().is_ok());
        });
    }
    enqueue_reading(
        &handler,
        Some("opted_out"),
        report("opted-out", OTHER_REPORT),
    )
    .await;
    assert_eq!(*purges_with_the_gate_free.lock().unwrap(), [true]);
    assert_eq!(pasted_rows(&handler, &project), Vec::<String>::new());
    let kernel = handler.kernel.kernel_store().unwrap();
    let live = kernel
        .decisions_for_objects_as_of(&ids, kernel.tip().unwrap())
        .unwrap();
    assert!(live.is_empty(), "the block's decision is retired: {live:?}");
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(
        pasted_rows(&handler, &project),
        Vec::<String>::new(),
        "the opting-out request's source holds off"
    );
    // On again.
    enqueue_reading(&handler, Some("on"), report("again", THIRD_REPORT)).await;
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(
        pasted_rows(&handler, &project),
        [pasted_row(THIRD_REPORT).2]
    );
}

/// A plan frozen with its block while its source held on, and published after an opt-out,
/// writes no block: the opt-out forgot every answer the project's sources hold, under the gate
/// every publication writes under, and a publication writes a plan's blocks only while its
/// source still holds on. The plan's other memories are written.
#[tokio::test]
async fn a_plan_frozen_before_an_opt_out_and_published_after_it_writes_no_block() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    let report = |id: &str, text: &str| json!([{"id":id,"role":"user","text":text}]);
    enqueue_reading(
        &handler,
        Some("on"),
        json!([
            {"id":"frozen-1","role":"user","text":PASTED_REPORT},
            {"id":"frozen-2","role":"user","text":RELAYED},
        ]),
    )
    .await;
    // No time to publish, so the round only freezes.
    capture_waits(&handler, Duration::ZERO);
    extraction_round(&handler, relayed_memory).await;
    let plans = frozen_plans(&store);
    assert!(
        plans.iter().any(|plan| plan.contains("PASTED_TEXT")),
        "{plans:?}"
    );
    enqueue_reading(
        &handler,
        Some("opted_out"),
        report("opted-out", OTHER_REPORT),
    )
    .await;
    // The next claim publishes the frozen plans, then hands out the opting-out request's source.
    capture_waits(&handler, Duration::from_secs(3));
    extraction_round(&handler, relayed_memory).await;
    assert_eq!(frozen_plans(&store), Vec::<String>::new());
    assert_eq!(
        searchable_memories(&handler, &project),
        [labeled_row(RELAYED)],
        "the frozen block is not written after the opt-out"
    );
}
