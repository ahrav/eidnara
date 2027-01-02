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
    let request = json!({"method":"memory.capture","session_id":session,"model":"test/model","messages":messages});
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

/// The stored row of [`RELAYED`], the quotation the test extractor names
/// another source's words.
fn relayed_row(text: &str) -> (String, kernel::SurfaceVisibility, String) {
    (
        "CONSTRAINTS".to_owned(),
        kernel::SurfaceVisibility::Labeled,
        format!("Relayed text: {text}"),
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
            relayed_row(RELAYED),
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
            .map(|row| row.text_and_mark())
            .collect::<Vec<_>>(),
        [format!("User stated: {rule}")],
        "a later session's block holds the rule and no pasted block"
    );
    // The one rule is judged, since it does not fit the session's block.
    let binding = capture_binding(&project, "pi");
    let config = DaemonConfig {
        memory_budget_tokens: 1.0,
        ..binding.config.clone()
    };
    handler.bind_route(test_route(7), SessionBinding { config, ..binding });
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
        let mut expected = vec![labeled_row(LEAD_IN), relayed_row(RELAYED)];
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
                format!("Relayed text: {RELAYED}"),
                format!("User stated: {LEAD_IN}")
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
    // reads the mark of the lines left out as its value, and the plan
    // freezes without the block. The fence names no output, so the
    // extractor's memory gains no failure line of the block and the
    // pasted block is the plan's only refused text.
    let framing = "The release job for PR 812 fails:";
    let empty = "ERROR: required secret is empty: NPM_TOKEN=";
    let long = "retrying the upload step ".repeat(100);
    let cut = format!("{framing}\n```dotenv\n{empty}\n{long}\n```");
    // Under a bare fence the extractor's memory also gains the failure
    // lines of the block, which the scan refuses as well: the source holds a
    // line between the assignment and the value, and the plan holds none.
    // The plan drops the pasted block first and the failure lines second,
    // and freezes with the quotation alone.
    let value = ["Qd6Gj5", "Cc3Ly4"].concat();
    let ending = format!("\n> npm publish\n{value} ERROR");
    let chained = |line: &str, ending: &str| format!("{line}\n```\n{empty}\n> {long}{ending}\n```");
    let publishing = "The publish job for PR 813 fails:";
    // Here the failure lines lie past the head the pasted block keeps, so
    // the store refuses the plan for the lines the extractor's memory
    // gained and for nothing of the pasted block: the plan drops the
    // failure lines and freezes with the quotation and the pasted block.
    let filler = "retrying the upload step\n".repeat(60);
    let distant = |line: &str, ending: &str| format!("{line}\n```\n{filler}{empty}{ending}\n```");
    let deploying = "The deploy job for PR 814 fails:";
    // An appended line that ends in the assignment holds no value, so the
    // plan keeps it, without the pasted block of the first message and with
    // that of the second.
    let tagging = "The tag job for PR 815 fails:";
    let signing = "The sign job for PR 816 fails:";
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":environment},
            {"id":"native-user-2","role":"user","text":cut},
            {"id":"native-user-3","role":"user","text":chained(publishing, &ending)},
            {"id":"native-user-4","role":"user","text":distant(deploying, &ending)},
            {"id":"native-user-5","role":"user","text":chained(tagging, "")},
            {"id":"native-user-6","role":"user","text":distant(signing, "")},
        ]),
        |message| {
            let text = message["text"].as_str().unwrap();
            match [framing, publishing, deploying, tagging, signing].into_iter().find(|line| text.starts_with(line)) {
                Some(line) => json!([{"category":"CONSTRAINTS","content":"A job of the pull request fails.","quote":line,"speaker":"user"}]),
                None => json!([]),
            }
        },
    )
    .await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (6, 0));
    let head = |line: &str| {
        let kept = ["retrying the upload step"; 38].join("\n");
        pasted_row(&format!("{line}\n```\n{kept}\n…\n```"))
    };
    let stored = searchable_memories(&handler, &project);
    assert!(
        stored.iter().all(|(_, _, text)| !text.contains(&value)),
        "a stored memory holds the value"
    );
    assert_eq!(
        stored,
        [
            pasted_row(
                "The deploy script printed its environment before it failed:\n```\nDB_PASSWORD='<REDACTED:db_password>'\nexit status 3\n```"
            ),
            labeled_row(framing),
            labeled_row(publishing),
            labeled_row(deploying),
            head(deploying),
            labeled_row(&format!("{tagging}\n{empty}")),
            labeled_row(&format!("{signing}\n{empty}")),
            head(signing),
        ]
    );
}

/// A Google OAuth access token a user pastes in a block is redacted in the
/// stored row, which keeps the rest of the block and the paragraph before it.
#[tokio::test]
async fn a_pasted_google_oauth_token_is_stored_redacted_with_the_text_around_it() {
    let (handler, _state, _store, _dir, project) = pasted_text_handler(true).await;
    let token = ["ya29.", "a0AfH6SMBq7Zt3Kp1", "Lm9Xw2Vb7Ny4Rc6Hd0"].concat();
    let text = format!(
        "The upload job printed this before it stopped:\n```\naccount ci-upload {token}\nexit status 7\n```"
    );
    capture_round(
        &handler,
        json!([{"id":"native-user-1","role":"user","text":text}]),
        |_| json!([]),
    )
    .await;
    assert_eq!(
        searchable_memories(&handler, &project),
        [pasted_row(
            "The upload job printed this before it stopped:\n```\naccount ci-upload <GOOGLE_OAUTH_TOKEN_REDACTED>\nexit status 7\n```"
        )]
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

/// The user's key as it stands when a source is extracted decides for every
/// route, whichever session sent the source and whatever the route saved at
/// its bind. After the user turned the key off, a session that connected
/// while it was on extracts a later session's report, and its own, and
/// neither plan holds a pasted block. With the key on, a session whose saved
/// settings hold it off stores the block.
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
    // Each rewrite carries its own modification time, so the tier cache
    // sees a change even when the filesystem's clock granularity would
    // give both writes one timestamp.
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
    let base = home.path().as_os_str().to_owned();
    let key = crate::memory_capture::UserConsent::of_user_tier(
        move || (Some(base.clone()), None),
        ConfigCache::pasted_text_enabled,
    );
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
        [pasted_row(PASTED_REPORT), relayed_row(RELAYED)]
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
    assert_eq!(*relayed, relayed_row(RELAYED));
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
            ..crate::memory_capture::CaptureWaits::for_test()
        },
    );
}

#[tokio::test]
async fn a_plan_frozen_with_the_key_on_stores_no_pasted_block_once_the_key_is_off() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(true).await;
    // With no time to commit, the submission freezes its plans and
    // publishes none.
    capture_waits(&handler, Duration::ZERO);
    capture_round(
        &handler,
        json!([
            {"id":"native-user-1","role":"user","text":PASTED_REPORT},
            {"id":"native-user-2","role":"user","text":RELAYED},
        ]),
        relayed_memory,
    )
    .await;
    let plans = frozen_plans(&store);
    assert_eq!(plans.len(), 2);
    assert!(plans[0].contains("PASTED_TEXT"), "{}", plans[0]);
    assert_eq!(searchable_memories(&handler, &project), []);
    // The user turns the key off. The route stays bound as it was.
    capture_waits(&handler, Duration::from_secs(3));
    set_pasted_text(&handler, false);
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (2, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [relayed_row(RELAYED)],
        "the plan's pasted block is not written; its job completes"
    );
}

/// A plan an earlier build froze holds a relayed quotation under `User stated:`, the label that
/// build gave every quotation of a user message. It is published as frozen: the row is stored and
/// served under the words of the plan, with no label chosen again from the speaker its rationale
/// records.
#[tokio::test]
async fn a_plan_frozen_before_the_relayed_label_is_published_as_frozen() {
    let (handler, _state, store, _dir, project) = pasted_text_handler(false).await;
    capture_waits(&handler, Duration::ZERO);
    capture_round(
        &handler,
        json!([{"id":"native-user-2","role":"user","text":RELAYED}]),
        relayed_memory,
    )
    .await;
    let plans = frozen_plans(&store);
    assert_eq!(plans.len(), 1);
    assert!(plans[0].contains("Relayed text: "), "{}", plans[0]);
    // The plan as the earlier build froze it.
    store
        .execute_tag_sql_for_test(
            "UPDATE memory_capture_jobs
             SET prepared_json = replace(prepared_json, 'Relayed text: ', 'User stated: ')
             WHERE prepared_json IS NOT NULL",
        )
        .unwrap();
    capture_waits(&handler, Duration::from_secs(3));
    assert_eq!(drain_plans(&handler, &store).await, "ready");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (1, 0));
    assert_eq!(
        searchable_memories(&handler, &project),
        [labeled_row(RELAYED)]
    );
}

/// The key is asked again when a plan is published. A plan frozen while the
/// key was on is published, after the user turned the key off, by a session
/// whose saved settings still hold it on: the pasted block is not written,
/// the job completes, and the extractor's memory has the id it has in a
/// build without the key.
#[tokio::test]
async fn a_plan_published_with_the_key_off_keeps_its_other_memories_and_their_ids() {
    // The extractor keeps the report's own sentence, so one plan holds a
    // memory of the extractor's and the pasted block.
    let extractor = |message: &Value| {
        if message["text"] == PASTED_REPORT {
            json!([{"category":"CONSTRAINTS","content":"The staging import stops after the schema change.","quote":LEAD_IN,"speaker":"user","lifetime":"status"}])
        } else {
            json!([])
        }
    };
    let source = || json!([{"id":"native-user-1","role":"user","text":PASTED_REPORT}]);
    let shared = tempfile::tempdir().unwrap();
    let project = shared.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    // A build with the key off throughout stores the extractor's memory
    // under the id its place in the plan gives it.
    let (control, _state, _store, _dir, _) = pasted_text_handler(false).await;
    bind_project(&control, &project);
    capture_round(&control, source(), extractor).await;
    let expected = searchable_rows(&control, &project);
    assert_eq!(expected.len(), 1);
    assert_eq!(expected[0].3, format!("User stated: {LEAD_IN}"));
    // The plan is frozen with the key on and published with it off.
    let (handler, _state, store, _dir, _) = pasted_text_handler(true).await;
    bind_earlier_session(&handler, &project);
    capture_waits(&handler, Duration::ZERO);
    capture_round(&handler, source(), extractor).await;
    let plans = frozen_plans(&store);
    assert_eq!(plans.len(), 1);
    assert!(
        plans[0].contains("PASTED_TEXT") && plans[0].contains("CONSTRAINTS"),
        "{}",
        plans[0]
    );
    capture_waits(&handler, Duration::from_secs(3));
    set_pasted_text(&handler, false);
    assert_eq!(drain_plans_on(&handler, &store, EARLIER).await, "ready");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.failed), (1, 0));
    assert_eq!(searchable_rows(&handler, &project), expected);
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
    let committed = [pasted_row(PASTED_REPORT), relayed_row(RELAYED)];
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
    // is a job of its own and its block is stored again.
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

/// The row of a pasted block behind a command's name holds the message's words, with no name ahead of them and no place of
/// theirs, where a quotation that opens at the same place has both.
#[tokio::test]
async fn a_pasted_block_behind_a_commands_name_is_stored_without_it() {
    let (handler, _state, _store, _dir, project) = pasted_text_handler(true).await;
    let opening = PASTED_REPORT.split_once("\n\n").unwrap().0;
    let message = json!({"id":"native-user-1","role":"user","text":format!("/debug {PASTED_REPORT}"),"words_at":7});
    capture_round(&handler, json!([message]), |_| {
        json!([{"category":"CONSTRAINTS","content":"The import stopped.","quote":opening,"speaker":"user","lifetime":"status"}])
    })
    .await;
    let rationale: Value = serde_json::from_str(&pasted_rationale(&handler, &project)).unwrap();
    assert!(rationale.get("words_at").is_none(), "{rationale}");
    let mut stored: Vec<String> = (searchable_rows(&handler, &project).into_iter())
        .map(|(_, _, _, text)| text)
        .collect();
    stored.sort();
    assert_eq!(stored[0], format!("From a user message: {PASTED_REPORT}"));
    assert!(
        stored[1].starts_with("User stated: /debug The staging import"),
        "{stored:?}"
    );
}
