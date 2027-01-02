//! Tests for the record of a project file the user named and the agent used, and for the
//! `NAMED_FILES` element a later session's `<project-memory>` block holds.

use super::*;

pub(super) const NOTES: &str = "docs/release-notes.md";
const BODY: &str = "Tag the release before publishing the crate.";

fn call(mid: &str, ordinal: u64, name: &str, input: Value) -> IngressMessage {
    IngressMessage {
        mid: mid.to_string(),
        ordinal,
        ck: WireMessage::from_parts(
            "assistant",
            vec![WireBlock::bare(BlockKind::ToolCall {
                id: format!("call-{mid}"),
                name: name.to_string(),
                input,
                provider_executed: false,
            })],
            None,
            ProviderExtras::new(),
            HarnessMeta {
                harness_id: Some(mid.to_string()),
                ..Default::default()
            },
        ),
    }
}

/// The result the tool answered the call of message `mid` with.
fn answer(mid: &str, ordinal: u64, name: &str, output: OutputKind) -> IngressMessage {
    IngressMessage {
        mid: format!("{mid}-result"),
        ordinal,
        ck: WireMessage::from_parts(
            "tool",
            vec![WireBlock::bare(BlockKind::ToolResult {
                id: format!("call-{mid}"),
                tool_name: name.to_string(),
                output: ToolOutput::bare(output),
                provider_executed: false,
            })],
            None,
            ProviderExtras::new(),
            HarnessMeta::default(),
        ),
    }
}

/// A call of `name` and the text the tool answered it with.
pub(super) fn answered(mid: &str, ordinal: u64, name: &str, input: Value) -> [IngressMessage; 2] {
    let done = OutputKind::Text {
        text: "done".into(),
    };
    [
        call(mid, ordinal, name, input),
        answer(mid, ordinal, name, done),
    ]
}

fn read(mid: &str, ordinal: u64, path: &str) -> [IngressMessage; 2] {
    answered(mid, ordinal, "read", json!({ "path": path }))
}

fn shell(mid: &str, ordinal: u64, command: &str) -> [IngressMessage; 2] {
    answered(mid, ordinal, "bash", json!({ "command": command }))
}

/// The route of a session of `harness` that names `person`, or nobody.
fn persons_binding(
    project: &Path,
    harness: &str,
    person: Option<&str>,
    session: &str,
) -> SessionBinding {
    SessionBinding {
        principal: person.map(str::to_owned),
        config: DaemonConfig {
            memory_auto_capture: true,
            ..default_test_config()
        },
        ..binding_with_harness(project.to_str().unwrap(), harness, session)
    }
}

fn session_binding(project: &Path, session: &str) -> SessionBinding {
    persons_binding(project, "pi", None, session)
}

/// A Pi window of `session`, whose working directory is the project root. The Pi row of a
/// tool call holds the call's part with its id, and the row of a tool result names that id
/// and states whether the call failed, as Pi writes them.
fn window(session: &str, messages: &[IngressMessage]) -> TransformRequest {
    let mut request = capture_transform_request(messages);
    request.session_id = session.to_string();
    request.working_directory = Some(String::new());
    let rows = request.native_messages.as_mut().unwrap();
    for (message, row) in messages.iter().zip(rows) {
        let native = &mut Arc::make_mut(row)["message"];
        match message.ck.content().first().map(|block| block.kind()) {
            Some(BlockKind::ToolCall {
                id, name, input, ..
            }) => {
                native["content"] = json!([{
                    "type": "toolCall", "id": id, "name": name, "arguments": input
                }]);
            }
            Some(BlockKind::ToolResult { id, output, .. }) => {
                let failed = !matches!(
                    output.kind,
                    OutputKind::Text { .. } | OutputKind::Json { .. } | OutputKind::Content { .. }
                );
                native["role"] = json!("toolResult");
                native["toolCallId"] = json!(id);
                native["isError"] = json!(failed);
            }
            _ => {}
        }
    }
    request
}

async fn project_with(files: &[(&str, &str)]) -> (Handler, tempfile::TempDir, PathBuf) {
    let (handler, _store, dir, project) =
        handler_with_store_and_kernel(Arc::new(ProducerState::default()), default_test_config())
            .await;
    for (path, body) in files {
        let path = project.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    (handler, dir, project)
}

pub(super) fn write(handler: &Handler, record: named_files::NamedFileRecord) -> usize {
    record.write(
        &handler.kernel,
        &handler.capture_commit_gate,
        &handler.named_files,
        || true,
    )
}

/// Shows the daemon one admitted pass of the binding's session and writes its record. Returns
/// how many files the record holds.
fn pass(handler: &Handler, binding: &SessionBinding, request: &TransformRequest) -> usize {
    handler
        .observe_named_files(binding, request)
        .and_then(|observed| {
            handler
                .named_files
                .keep(&binding.reader(), &binding.session, &observed, now_ms())
        })
        .map_or(0, |record| write(handler, record))
}

/// Plays one turn of `session`: the pass that shows the user's message and the pass that
/// shows the turn's calls. Returns how many files the turn recorded.
fn turn(
    handler: &Handler,
    project: &Path,
    session: &str,
    said: &str,
    calls: impl IntoIterator<Item = IngressMessage>,
) -> usize {
    let binding = session_binding(project, session);
    let mut messages = vec![ck(&format!("{session}-u1"), 1, said)];
    assert_eq!(
        pass(handler, &binding, &window(session, &messages)),
        0,
        "a message no call follows shows no use"
    );
    messages.extend(calls);
    pass(handler, &binding, &window(session, &messages))
}

/// Waits for the tracked jobs the handler started.
async fn settle(handler: &Handler) {
    handler.tasks.close();
    tokio::time::timeout(Duration::from_secs(10), handler.tasks.wait())
        .await
        .unwrap();
    handler.tasks.reopen();
}

/// The stored records of the project, each as its path and its rationale, read from the Kernel
/// by the domain's name.
fn stored_records(handler: &Handler, project: &Path) -> Vec<(String, Value)> {
    let store = handler.kernel.kernel_store().unwrap();
    let binding = session_binding(project, "reader");
    let read = kernel_routes::read::read_visible_within(
        &store,
        &binding.kernel_project,
        kernel::Surface::ExplicitSearch,
        Some(store.tip().unwrap()),
        kernel_routes::read::RowSelection::DomainDecisions("named-files"),
        (1_000, 1 << 20),
    )
    .unwrap();
    let mut records: Vec<(String, Value)> = read
        .rows
        .iter()
        // The listing's beginning row shares the domain and is no use record.
        .filter(|row| row.object.source_kind != "unread_doc_recorder")
        .map(|row| {
            let decision = &read.decisions[&row.object.object_id];
            assert_eq!(row.object.domain_id, "named-files");
            assert_eq!(row.object.source_id, "named_file_use");
            assert_eq!(decision.decision_kind, "named_file_use");
            assert!(decision.object_id.starts_with("nfu_"), "{decision:?}");
            (
                decision.payload.summary.clone(),
                serde_json::from_str(&decision.payload.rationale).unwrap(),
            )
        })
        .collect();
    records.sort_by(|left, right| left.0.cmp(&right.0));
    records
}

fn stored_paths(handler: &Handler, project: &Path) -> Vec<String> {
    stored_records(handler, project)
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}

fn delivered_lines(handler: &Handler, project: &Path, session: &str) -> Vec<String> {
    lines_read_by(handler, &session_binding(project, session))
}

/// The lines of the element a pass of `session` reads under a memory budget of `budget`
/// tokens.
fn delivered_lines_within(
    handler: &Handler,
    project: &Path,
    session: &str,
    budget: f64,
) -> Vec<String> {
    let mut binding = session_binding(project, session);
    binding.config.memory_budget_tokens = budget;
    lines_read_by(handler, &binding)
}

/// The lines of the element that a pass on the binding's route reads.
fn lines_read_by(handler: &Handler, binding: &SessionBinding) -> Vec<String> {
    let read = handler
        .project_memory_read(binding, &binding.config, &binding.session)
        .unwrap();
    assert!(
        matches!(read, canonical_memory::CanonicalMemoryRead::Available(_)),
        "{:?}",
        read.composition()
    );
    read.rows()
        .iter()
        .filter(|row| row.category == memory_render::NAMED_FILES_SECTION)
        .map(|row| row.content.clone())
        .collect()
}

/// The last-change clause of the line of a file that shows its modification time: the UTC
/// minute of the time the file system holds for `path`, and `on disk`.
fn changed_on_disk(project: &Path, path: &str) -> String {
    let modified: chrono::DateTime<chrono::Utc> = std::fs::metadata(project.join(path))
        .unwrap()
        .modified()
        .unwrap()
        .into();
    format!(
        "; last changed {} on disk",
        modified.format("%Y-%m-%dT%H:%MZ")
    )
}

/// The paths the lines of [`delivered_lines`] hold, in order.
fn delivered_paths(handler: &Handler, project: &Path, session: &str) -> Vec<String> {
    paths_of(&delivered_lines(handler, project, session))
}

fn paths_of(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.split(' ').next().unwrap().to_owned())
        .collect()
}

/// The user names a document and the agent reads it: the stored record holds the path, the
/// session, and the time of the pass, the next session's block holds the path and the number
/// of sessions that used it on a line of its own, and neither holds the document's text. Once
/// the file is removed the block holds no line for it.
#[tokio::test]
async fn a_named_file_the_agent_read_is_delivered_by_path_while_it_exists() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let said = format!("The release steps are written down in {NOTES}. Follow them.");
    let before = now_ms();
    let shown = OutputKind::Text { text: BODY.into() };
    let calls = [
        call("a1", 2, "read", json!({ "path": NOTES })),
        answer("a1", 3, "read", shown),
    ];
    assert_eq!(turn(&handler, &project, "s1", &said, calls), 1);

    let records = stored_records(&handler, &project);
    assert_eq!(records.len(), 1, "{records:?}");
    let (path, rationale) = &records[0];
    assert_eq!(path, "docs/release-notes.md");
    let fields = rationale.as_object().unwrap();
    let mut keys: Vec<&str> = fields.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["session", "source", "used_ms"]);
    assert_eq!(fields["source"], "named_file_use");
    assert_eq!(fields["session"], "s1");
    assert!(
        (before..=now_ms()).contains(&fields["used_ms"].as_i64().unwrap()),
        "{rationale}"
    );
    assert!(!rationale.to_string().contains("Tag the release"));

    let binding = session_binding(&project, "s2");
    let read = canonical_memory::read_project_memory(
        &handler.kernel,
        &binding.kernel_project,
        "s2",
        binding.config.memory_budget_tokens,
    );
    let block = memory_render::render_delivered_memory_block(read.rows());
    let lines: Vec<&str> = block.lines().collect();
    assert!(lines[1].starts_with("<NAMED_FILES note=\""), "{block}");
    assert!(
        lines[2]
            .starts_with("docs/release-notes.md (the agent used it in 1 earlier session, last on "),
        "the line is the path and its use, with no id: {block}"
    );
    assert_eq!(lines[3], "</NAMED_FILES>", "{block}");
    assert!(!block.contains("Tag the release"), "{block}");
    assert!(!block.contains("nfu_"), "{block}");
    assert!(
        delivered_lines(&handler, &project, "s1").is_empty(),
        "the session that used the file holds the use in its own conversation"
    );

    std::fs::remove_file(project.join(NOTES)).unwrap();
    assert!(delivered_lines(&handler, &project, "s2").is_empty());
}

/// A file the agent passes to a shell command is recorded when the command line holds its
/// path as a word, with shell punctuation around it, and a file the user names with Pi's `@`
/// reference is recorded under its path.
#[tokio::test]
async fn a_named_script_the_agent_ran_and_a_pi_file_reference_are_recorded() {
    let (handler, _dir, project) =
        project_with(&[("tools/check-links.sh", "#!/bin/sh\n"), (NOTES, BODY)]).await;
    let said = "Run `sh tools/check-links.sh` before you finish and fix what it reports.";
    let ran = shell("a1", 2, "sh tools/check-links.sh; echo rc=$?");
    assert_eq!(turn(&handler, &project, "s1", said, ran), 1);
    assert_eq!(
        delivered_paths(&handler, &project, "reader"),
        ["tools/check-links.sh"]
    );

    let said = format!("Summarize @{NOTES} for me.");
    let calls = read("a1", 2, &format!("@{NOTES}"));
    assert_eq!(turn(&handler, &project, "s2", &said, calls), 1);
    assert_eq!(
        stored_paths(&handler, &project),
        [NOTES, "tools/check-links.sh"]
    );
}

/// A pass records a file only when the user's message names it, a call of Pi's `read` or
/// `bash` after the message uses it, the call's result is no error, and the path names a
/// regular file: a file the agent found by itself, a file the user named that no call
/// touched, a file only an edit call names, a read that failed, and a path that names no
/// file are each left out.
#[tokio::test]
async fn a_pass_records_only_named_files_a_read_or_a_command_used() {
    let (handler, _dir, project) = project_with(&[
        (NOTES, BODY),
        ("src/parser.rs", "fn parse() {}\n"),
        ("README.md", "# Demo\n"),
    ])
    .await;

    // Found by the agent, named by nobody.
    let unnamed = read("a1", 2, "README.md");
    assert_eq!(
        turn(&handler, &project, "s1", "Please add a changelog.", unnamed),
        0
    );

    // Named and never opened.
    let said = format!("Keep {NOTES} in mind for later.");
    assert_eq!(turn(&handler, &project, "s2", &said, []), 0);

    // Named, and named by an edit call alone.
    let edit = answered(
        "a1",
        2,
        "edit",
        json!({ "path": "src/parser.rs", "oldText": "{}", "newText": "{ todo!() }" }),
    );
    let said = "Fix the bug in src/parser.rs.";
    assert_eq!(turn(&handler, &project, "s3", said, edit), 0);

    // Named, and read by a call the tool answered with an error.
    let failed = OutputKind::ErrorText {
        text: "permission denied".into(),
    };
    let calls = [
        call("a1", 2, "read", json!({ "path": NOTES })),
        answer("a1", 3, "read", failed),
    ];
    let said = format!("Read {NOTES} first.");
    assert_eq!(turn(&handler, &project, "ses", &said, calls), 0);

    // Named and read, and absent from the project.
    let said = "Show me docs/handover.md.";
    let calls = shell("a1", 2, "cat docs/handover.md");
    assert_eq!(turn(&handler, &project, "s5", said, calls), 0);

    // Named, and read by a call that stands in the answer to a transient result, or by one without a result whose id that
    // call has again.
    let mut unanswered = call("a2", 2, "read", json!({ "path": NOTES }));
    unanswered.mid = "a0".to_owned();
    for (ahead, path) in [(vec![], NOTES), (vec![unanswered], "README.md")] {
        let mut messages = vec![ck("u1", 1, &format!("Read {NOTES} first."))];
        messages.extend(ahead);
        messages.extend(answered("a1", 3, "vault", json!({})));
        messages.extend(read("a2", 5, path));
        let mut shown = window("s6", &messages);
        let binding = session_binding(&project, "s6");
        let tools = super::transient_tests::listed(&["vault"]);
        shown.transient_answers = transient::TransientAnswers::of(
            &shown.messages,
            &[],
            &tools,
            &BTreeMap::new(),
            transient::LastWindow::default(),
        );
        assert_eq!(pass(&handler, &binding, &shown), 0);
    }

    assert!(stored_records(&handler, &project).is_empty());
    assert!(delivered_lines(&handler, &project, "s9").is_empty());
}

/// A session records a path once. Later passes of the turn and a later turn that names the
/// file again add nothing, and a later turn records the new file it names.
#[tokio::test]
async fn a_session_records_each_path_once_over_its_turns() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    let binding = session_binding(&project, "s1");
    let said = format!("Read {NOTES} first.");
    let mut messages = vec![ck("s1-u1", 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    assert_eq!(pass(&handler, &binding, &window("s1", &messages)), 1);
    messages.extend(read("a2", 3, NOTES));
    assert_eq!(pass(&handler, &binding, &window("s1", &messages)), 0);

    let again = format!("Now compare {NOTES} with docs/plan.md.");
    messages.push(ck("s1-u2", 4, &again));
    assert_eq!(pass(&handler, &binding, &window("s1", &messages)), 0);
    messages.extend(read("a3", 5, NOTES));
    assert_eq!(pass(&handler, &binding, &window("s1", &messages)), 0);
    messages.extend(read("a4", 6, "docs/plan.md"));
    assert_eq!(pass(&handler, &binding, &window("s1", &messages)), 1);
    assert_eq!(stored_paths(&handler, &project), ["docs/plan.md", NOTES]);
    assert_eq!(
        stored_records(&handler, &project)
            .iter()
            .map(|(_, rationale)| rationale["session"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>(),
        ["s1", "s1"]
    );
}

/// An observation holds the paths the message names that the session has yet to record, in
/// the order the calls use them, and is none once the session has recorded each of them.
#[tokio::test]
async fn an_observation_holds_the_unrecorded_paths_in_the_order_of_their_use() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    let binding = session_binding(&project, "s1");
    let said = format!("Compare {NOTES} with docs/plan.md and docs/later.md.");
    let mut messages = vec![ck("s1-u1", 1, &said)];
    messages.extend(read("a1", 2, "docs/later.md"));
    messages.extend(read("a2", 3, "docs/plan.md"));
    messages.extend(read("a3", 4, NOTES));
    let request = window("s1", &messages);
    let observed = || {
        handler
            .observe_named_files(&binding, &request)
            .map(|observed| observed.paths().to_vec())
    };
    assert_eq!(
        observed().unwrap(),
        ["docs/later.md", "docs/plan.md", NOTES]
    );
    // The pass records the two paths that name files.
    assert_eq!(pass(&handler, &binding, &request), 2);
    assert_eq!(observed().unwrap(), ["docs/later.md"]);
    std::fs::write(project.join("docs/later.md"), "Later.\n").unwrap();
    assert_eq!(pass(&handler, &binding, &request), 1);
    assert_eq!(observed(), None);
}

/// A file is used by a call that follows the last message the user typed, when that message
/// names the file. The rows before that message show nothing: a fork copies its parent's rows
/// into a session of another id.
#[tokio::test]
async fn a_call_uses_a_file_the_last_typed_message_names() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    let names_plan = "Now look at docs/plan.md.";

    // The read precedes the message that names the file.
    let binding = session_binding(&project, "s1");
    let mut messages = vec![ck("s1-u1", 1, "Have a look around.")];
    messages.extend(read("a1", 2, "docs/plan.md"));
    messages.push(ck("s1-u2", 3, names_plan));
    messages.push(wire_with_role("a2", 4, "assistant", "It is a plan."));
    assert_eq!(pass(&handler, &binding, &window("s1", &messages)), 0);
    messages.extend(read("a3", 5, "docs/plan.md"));
    assert_eq!(pass(&handler, &binding, &window("s1", &messages)), 1);

    // The message that names the file is followed by a message that names none, and the
    // read follows that one.
    let binding = session_binding(&project, "s2");
    let said = format!("Read {NOTES} first.");
    let mut messages = vec![ck("s2-u1", 1, &said), ck("s2-u2", 2, "Go on.")];
    messages.extend(read("a1", 3, NOTES));
    assert_eq!(pass(&handler, &binding, &window("s2", &messages)), 0);

    // A file the turn reads and then edits is used: the record says the file was read.
    let binding = session_binding(&project, "s3");
    let mut messages = vec![ck("s3-u1", 1, names_plan)];
    messages.extend(read("a1", 2, "docs/plan.md"));
    messages.extend(answered(
        "a2",
        3,
        "edit",
        json!({ "path": "docs/plan.md", "oldText": "Plan", "newText": "Plans" }),
    ));
    assert_eq!(pass(&handler, &binding, &window("s3", &messages)), 1);

    // A fork's first pass shows its parent's last turn before the message typed in the
    // fork, and records none of the parent's uses under the fork's id.
    let fork = session_binding(&project, "ses");
    let mut messages = vec![ck("s0-u1", 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    messages.push(ck("s4-u1", 3, "Thanks."));
    assert_eq!(pass(&handler, &fork, &window("ses", &messages)), 0);

    // The window can also end ahead of the message typed in the fork, which then follows it. The
    // same rows as the whole session are its own turn.
    messages.pop();
    let mut request = window("ses", &messages);
    request.suffix_follows = true;
    assert_eq!(pass(&handler, &fork, &request), 0);
    assert_eq!(
        stored_paths(&handler, &project),
        ["docs/plan.md", "docs/plan.md"]
    );
    request.suffix_follows = false;
    assert_eq!(pass(&handler, &fork, &request), 1);
}

/// A session records files while its working directory is the project root, where the
/// relative path a `read` call opens names the file of that path and a `bash` command line
/// is matched by its spelling from the project root. A request that carries no working
/// directory, or the directory of a package, records nothing.
#[tokio::test]
async fn a_session_records_files_at_the_project_root() {
    let (handler, _dir, project) = project_with(&[
        ("README.md", "# Root\n"),
        ("packages/app/README.md", "# App\n"),
    ])
    .await;
    let binding = session_binding(&project, "s1");
    let mut messages = vec![ck("s1-u1", 1, "Follow README.md.")];
    messages.extend(read("a1", 2, "README.md"));
    let mut request = window("s1", &messages);
    for elsewhere in [None, Some("packages/app"), Some("../elsewhere"), Some(".")] {
        request.working_directory = elsewhere.map(str::to_owned);
        assert_eq!(pass(&handler, &binding, &request), 0, "{elsewhere:?}");
    }
    request.working_directory = Some(String::new());
    assert_eq!(pass(&handler, &binding, &request), 1);
    assert_eq!(stored_paths(&handler, &project), ["README.md"]);
}

/// A session's recorded paths are held for each project a route binds it to: one session id
/// under two project roots that hold the same relative file records the file in each project.
#[tokio::test]
async fn one_session_id_records_a_path_in_each_project_it_is_bound_to() {
    let (handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(other.join("docs")).unwrap();
    std::fs::write(other.join(NOTES), "Other notes.\n").unwrap();
    let said = format!("Read {NOTES} first.");
    let mut messages = vec![ck("shared-u1", 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    for root in [&project, &other] {
        let binding = session_binding(root, "shared");
        assert_eq!(pass(&handler, &binding, &window("shared", &messages)), 1);
        assert_eq!(pass(&handler, &binding, &window("shared", &messages)), 0);
        assert_eq!(stored_paths(&handler, root), [NOTES]);
    }
}

/// A path outside the project, through a symbolic link to a file or to a directory, or into
/// the project's Git store is no file of the project. A recorded path whose directory a link
/// later replaces is delivered no longer.
#[tokio::test]
async fn a_path_outside_the_project_and_a_link_are_left_out() {
    let (handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("outside.md"), "Elsewhere.\n").unwrap();
    std::fs::write(outside.join("release-notes.md"), "Elsewhere.\n").unwrap();
    std::os::unix::fs::symlink(outside.join("outside.md"), project.join("linked.md")).unwrap();
    std::os::unix::fs::symlink(&outside, project.join("linked-dir")).unwrap();
    std::fs::create_dir_all(project.join(".git")).unwrap();
    std::fs::write(project.join(".git/config"), "[core]\n").unwrap();

    let elsewhere = outside.join("outside.md");
    let said = format!(
        "See {}, linked.md, linked-dir/outside.md, ../outside/outside.md, docs/../linked.md \
         and .git/config.",
        elsewhere.display()
    );
    let calls = [
        read("a1", 2, elsewhere.to_str().unwrap()),
        read("a2", 3, "linked.md"),
        read("a3", 4, "linked-dir/outside.md"),
        shell("a4", 5, "cat ../outside/outside.md .git/config"),
        read("a5", 6, "docs/../linked.md"),
    ]
    .into_iter()
    .flatten();
    assert_eq!(turn(&handler, &project, "s2", &said, calls), 0);
    assert!(stored_records(&handler, &project).is_empty());

    let said = format!("Read {NOTES} first.");
    assert_eq!(
        turn(&handler, &project, "s3", &said, read("a1", 2, NOTES)),
        1
    );
    assert_eq!(delivered_paths(&handler, &project, "reader"), [NOTES]);
    std::fs::remove_dir_all(project.join("docs")).unwrap();
    std::os::unix::fs::symlink(&outside, project.join("docs")).unwrap();
    assert!(project.join(NOTES).is_file());
    assert!(delivered_lines(&handler, &project, "reader").is_empty());
}

/// A file more sessions used comes first, then the file used last, then the lesser path. The
/// element holds at most eight lines, looks for the files of the first 32 paths, and lists a
/// recorded path only when it is one the recorder writes.
#[tokio::test]
async fn the_element_orders_files_by_sessions_then_last_use_then_path() {
    let names: Vec<String> = (0..12)
        .map(|index| format!("docs/guide-{index:02}.md"))
        .collect();
    let files: Vec<(&str, &str)> = names
        .iter()
        .map(|name| (name.as_str(), "Guide.\n"))
        .collect();
    let (handler, _dir, project) = project_with(&files).await;
    let store = handler.kernel.kernel_store().unwrap();
    let binding = session_binding(&project, "reader");
    let record = |session: &str, name: &str, used_ms: i64| {
        named_files::record(
            &store,
            &binding.kernel_project,
            session,
            name,
            used_ms,
            Instant::now() + Duration::from_secs(5),
        )
        .unwrap();
    };
    let day = 86_400_000;
    // One session each, used on days 1 to 12 in an order that differs from the paths' order;
    // guides 3 and 4 share a time.
    for (index, used_day) in [5, 9, 1, 7, 7, 12, 2, 11, 3, 10, 4, 8]
        .into_iter()
        .enumerate()
    {
        record(&format!("s{index}"), &names[index], used_day * day);
    }
    // A second session used guide 2, the one used longest ago.
    record("again", &names[2], 6 * day);

    // A budget whose eighth holds the element's note and more than eight of these lines, so
    // the eight-line bound decides.
    let roomy = 8_000.0;
    let listed =
        |session: &str| paths_of(&delivered_lines_within(&handler, &project, session, roomy));
    let eight = [2, 5, 7, 9, 1, 11, 3, 4].map(|index: usize| names[index].clone());
    assert_eq!(listed("reader"), eight);
    // The eighth of the default budget holds the note and a leading run of the same lines.
    let lines = delivered_lines(&handler, &project, "reader");
    assert!((2..=8).contains(&lines.len()), "{lines:?}");
    assert_eq!(paths_of(&lines), eight[..lines.len()]);
    assert_eq!(
        lines[0],
        format!(
            "docs/guide-02.md (the agent used it in 2 earlier sessions, last on 1970-01-07{})",
            changed_on_disk(&project, "docs/guide-02.md")
        )
    );
    assert_eq!(
        lines[1],
        format!(
            "docs/guide-05.md (the agent used it in 1 earlier session, last on 1970-01-13{})",
            changed_on_disk(&project, "docs/guide-05.md")
        )
    );
    // The reading session's own records are left out of its block.
    assert_eq!(listed("s5")[..2], [names[2].clone(), names[7].clone()]);

    // Two newer records of paths no recorder writes, one with a space and one of 257 bytes:
    // they take two of the 32 places that are looked for and are never listed, so the eight
    // lines are the ones before.
    std::fs::write(project.join("docs/with space.md"), "Odd.\n").unwrap();
    record("odd", "docs/with space.md", 39 * day);
    let long = format!("docs/{}.md", "a".repeat(249));
    assert_eq!(long.len(), 257);
    std::fs::write(project.join(&long), "Long.\n").unwrap();
    record("odd", &long, 38 * day);
    assert_eq!(listed("reader"), eight);
    // Newer records of 28 absent files: guide 2 is the first path, the absent files and the
    // two odd paths take the next 30, guide 5 is the 32nd and the last that is looked for,
    // and guide 7 is the 33rd.
    for index in 0..28 {
        record(
            "ghost",
            &format!("docs/ghost-{index:02}.md"),
            40 * day + index,
        );
    }
    assert_eq!(listed("reader"), [names[2].clone(), names[5].clone()]);
}

/// The records come from primary Pi sessions whose configuration permits memory capture, and
/// from messages the user typed: a subagent's pass, a session with capture off, a session of
/// another harness, and rows of the user role that the user did not type record nothing.
#[tokio::test]
async fn a_record_needs_a_primary_pi_session_with_capture_and_a_typed_message() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    let said = format!("Read {NOTES} first.");
    let play = |binding: &SessionBinding, subagent: bool| {
        let session = binding.session.clone();
        let mut messages = vec![ck(&format!("{session}-u1"), 1, &said)];
        messages.extend(read("a1", 2, NOTES));
        let mut request = window(&session, &messages);
        request.is_subagent = subagent;
        pass(&handler, binding, &request)
    };

    assert_eq!(play(&session_binding(&project, "subagent"), true), 0);
    let mut capture_off = session_binding(&project, "capture-off");
    capture_off.config.memory_auto_capture = false;
    assert_eq!(play(&capture_off, false), 0);
    let mut other_harness = session_binding(&project, "other-harness");
    other_harness.harness = "opencode".to_string();
    assert_eq!(play(&other_harness, false), 0);
    assert!(stored_records(&handler, &project).is_empty());

    // A summary row and a synthetic row of the user role name a second file after the typed
    // message: the typed message stays the one whose files are read.
    let binding = session_binding(&project, "typed");
    let mut summary = ck("typed-x1", 2, "Earlier the user asked about docs/plan.md.");
    summary.ck.meta.summary = true;
    let mut synthetic = ck("typed-x2", 3, "Reminder: docs/plan.md is open.");
    synthetic.ck.meta.synthetic = true;
    let mut messages = vec![ck("typed-u1", 1, &said), summary, synthetic];
    messages.extend(read("a1", 4, NOTES));
    messages.extend(read("a2", 5, "docs/plan.md"));
    assert_eq!(pass(&handler, &binding, &window("typed", &messages)), 1);
    assert_eq!(stored_paths(&handler, &project), [NOTES]);

    // A row of the user role that Pi's own row gives another role is no typed message.
    let binding = session_binding(&project, "custom");
    let mut messages = vec![ck("custom-u1", 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    let mut request = window("custom", &messages);
    request.native_messages.as_mut().unwrap()[0] = Arc::new(
        json!({"id": "custom-u1", "message": {"role": "custom", "content": said.as_str()}}),
    );
    assert_eq!(pass(&handler, &binding, &request), 0);
    assert_eq!(play(&session_binding(&project, "control"), false), 1);
}

/// A pass observed before a session deletion writes no record after it: the record is
/// refused when it is taken, and a record already taken writes nothing, whether the memo
/// forgot the session or the `session.delete` route ran. A write that starts while the
/// deletion's gate is held, and that the deletion precedes, writes nothing.
#[tokio::test]
async fn a_pass_observed_before_a_deletion_writes_no_record() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    let observe = |session: &str| observed_use(&handler, &project, session);
    let keep = |binding: &SessionBinding, observed: &named_files::Observed| {
        handler.named_files.keep(
            &binding.kernel_project,
            &binding.session,
            observed,
            now_ms(),
        )
    };

    // Deleted between the observation and the record.
    let (binding, observed) = observe("s1");
    handler.named_files.delete_session("s1");
    assert!(keep(&binding, &observed).is_none());

    // Deleted over the route between the record and its write.
    let (binding, observed) = observe("writer");
    let record = keep(&binding, &observed).expect("the file exists");
    let deleted = handler
        .dispatch_value_for_test(
            test_route(WRITER),
            json!({"method": "session.delete", "session_id": "writer"}),
        )
        .await;
    assert!(
        matches!(deleted, PreparedOutcome::Response(_)),
        "{deleted:?}"
    );
    assert_eq!(write(&handler, record), 0);

    // Deleted while the write waits for the gate the deletion holds.
    let (binding, observed) = observe("s2");
    let record = keep(&binding, &observed).expect("the file exists");
    let gate = handler.capture_commit_gate.lock().unwrap();
    let written = std::thread::scope(|scope| {
        let writing = scope.spawn(|| write(&handler, record));
        handler.named_files.delete_session("s2");
        drop(gate);
        writing.join().unwrap()
    });
    assert_eq!(written, 0);
    assert!(stored_records(&handler, &project).is_empty());

    // A pass observed after the deletion records as any pass does.
    let (binding, observed) = observe("s2");
    let record = keep(&binding, &observed).expect("the file exists");
    assert_eq!(write(&handler, record), 1);
}

/// A `session.delete` that is refused, on a route of a root without the session's lineage, fences no pass: the record of a pass observed ahead of it is written. The control is the deletion over the session's own route in `a_pass_observed_before_a_deletion_writes_no_record`.
#[tokio::test]
async fn a_pass_observed_before_a_refused_deletion_writes_its_record() {
    let (handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    // The session's lineage is on the project: a live transform route of it there.
    let lineage = ("writer".to_string(), canonical_root(&project));
    let routes = &handler.transform_route_channels;
    routes.lock().unwrap().insert(test_route(WRITER), lineage);
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    let at_the_other_root = test_route(WRITER + 1);
    handler.bind_route(at_the_other_root, session_binding(&other, "writer"));
    let (binding, observed) = observed_use(&handler, &project, "writer");
    let record = handler
        .named_files
        .keep(
            &binding.kernel_project,
            &binding.session,
            &observed,
            now_ms(),
        )
        .expect("the file exists");
    let request = json!({"method": "session.delete", "session_id": "writer"});
    let refused = handler
        .dispatch_value_for_test(at_the_other_root, request)
        .await;
    assert_eq!(error_frame(refused).0, "session_unresolved");
    assert_eq!(write(&handler, record), 1);
}

/// The record's write takes a gate that an earlier holder's panic poisoned, holds it while its commit waits for
/// the Kernel's writer, and is kept. Where it panics at that gate or gives it up nobody holds the gate. The gate
/// keeps the id of a session deleted ahead of the panic, and its poison lifts no fence: the record of a pass
/// observed ahead of a deletion over its route still writes nothing.
#[tokio::test]
async fn a_file_is_recorded_behind_a_panic_under_the_capture_commit_gate() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    poison_the_gate_behind_a_deletion(&handler, &project).await;
    let (binding, observed) = observed_use(&handler, &project, "s1");
    let kernel = handler.kernel.kernel_store().unwrap();
    let (release, holder) = memory_auto_delivery_tests::hold_writer(&kernel);
    handler.keep_named_files(&binding, &observed, now_ms());
    until_the_gate_is_held(&handler).await;
    drop(release);
    holder.join().unwrap();
    settle(&handler).await;
    assert_eq!(stored_records(&handler, &project).len(), 1);
    assert_the_gate_kept_the_deleted_session(&handler).await;

    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    let (binding, observed) = observed_use(&handler, &project, "writer");
    let record = handler
        .named_files
        .keep(
            &binding.kernel_project,
            &binding.session,
            &observed,
            now_ms(),
        )
        .expect("the file exists");
    let request = json!({"method": "session.delete", "session_id": "writer"});
    let deleted = handler
        .core
        .handle_session_delete_value(test_route(WRITER), &request)
        .await;
    assert_eq!(tool_body(deleted)["ok"], json!(true));
    assert!(handler.capture_commit_gate.is_poisoned());
    assert_eq!(write(&handler, record), 0);
    assert_eq!(stored_records(&handler, &project).len(), 1);
}

/// The binding of `session`, and what the daemon observes of a pass of it that used [`NOTES`].
pub(super) fn observed_use(
    handler: &Handler,
    project: &Path,
    session: &str,
) -> (SessionBinding, named_files::Observed) {
    let binding = session_binding(project, session);
    let observed = observed_on(handler, &binding);
    (binding, observed)
}

fn observed_on(handler: &Handler, binding: &SessionBinding) -> named_files::Observed {
    let session = &binding.session;
    let said = format!("Read {NOTES} first.");
    let mut messages = vec![ck(&format!("{session}-u1"), 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    handler
        .observe_named_files(binding, &window(session, &messages))
        .expect("the window shows a use")
}

/// A pass that runs while a deletion waits for a memo, its store commit behind it, records no file and stores no
/// text. A pass behind the deletion records. Where the count advances ahead of the wait, the record is written, and
/// where the deletion takes the checkpoints' memo first, the checkpoint stores the deleted session's text.
#[tokio::test]
async fn a_pass_beside_a_delete_that_waits_for_a_memo_writes_nothing() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    let keep = |binding: &SessionBinding, observed: &named_files::Observed| {
        handler
            .named_files
            .keep(
                &binding.kernel_project,
                &binding.session,
                observed,
                now_ms(),
            )
            .expect("the file exists")
    };
    let messages = [capture_ingress(
        "m1",
        "assistant",
        "Production listens on 8080.",
        1,
    )];
    let beside = async {
        let (binding, observed) = observed_use(&handler, &project, "writer");
        let checkpoint = handler
            .capture_checkpoint(
                handler.store().unwrap(),
                &binding,
                &capture_transform_request(&messages),
                1,
                &metered_decode::unbounded_reserve(),
            )
            .expect("an unseen fragment needs the store");
        (keep(&binding, &observed), checkpoint)
    };
    let behind = async |(record, checkpoint): (_, crate::memory_capture::CaptureCheckpoint)| {
        assert_eq!(write(&handler, record), 0);
        assert!(stored_records(&handler, &project).is_empty());
        assert_eq!(checkpoint.run().await, 0);
    };
    let deleted = (WRITER, project.as_path(), "writer");
    around_a_delete_at_the_native_memo(&handler, deleted, beside, behind).await;
    let (binding, observed) = observed_use(&handler, &project, "writer");
    assert_eq!(write(&handler, keep(&binding, &observed)), 1);
}

/// A `session.delete` that ends between its Kernel step and its memory-store step fences
/// the record of a pass observed before it: the record's write stores nothing. A pass
/// observed after that delete records.
#[tokio::test]
async fn a_deletion_that_ends_partway_fences_a_pass_observed_before_it() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    let binding = session_binding(&project, "writer");
    let said = format!("Read {NOTES} first.");
    let mut messages = vec![ck("writer-u1", 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    let observed = handler
        .observe_named_files(&binding, &window("writer", &messages))
        .expect("the window shows a use");
    let record = handler
        .named_files
        .keep(
            &binding.kernel_project,
            &binding.session,
            &observed,
            now_ms(),
        )
        .expect("the file exists");
    handler
        .source_capture
        .stop_after_retirement
        .store(true, std::sync::atomic::Ordering::Release);
    let stopped = handler
        .dispatch_value_for_test(
            test_route(WRITER),
            json!({"method": "session.delete", "session_id": "writer"}),
        )
        .await;
    assert!(
        matches!(&stopped, PreparedOutcome::Error { code, .. } if code == "injected_stop"),
        "{stopped:?}"
    );
    assert_eq!(write(&handler, record), 0);
    assert!(stored_records(&handler, &project).is_empty());

    let observed = handler
        .observe_named_files(&binding, &window("writer", &messages))
        .expect("the window shows a use");
    let record = handler
        .named_files
        .keep(
            &binding.kernel_project,
            &binding.session,
            &observed,
            now_ms(),
        )
        .expect("the file exists");
    assert_eq!(write(&handler, record), 1);
}

/// Two records taken of one observation before either is written: the first write records
/// the path, and the second finds the path recorded under the gate and writes nothing. A
/// record taken while the session had a place writes nothing once the places are taken.
#[tokio::test]
async fn a_write_rechecks_the_sessions_paths_and_places_under_the_gate() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let binding = session_binding(&project, "s1");
    let said = format!("Read {NOTES} first.");
    let mut messages = vec![ck("s1-u1", 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    let observed = handler
        .observe_named_files(&binding, &window("s1", &messages))
        .expect("the window shows a use");
    let keep = |session: &str| {
        handler
            .named_files
            .keep(&binding.kernel_project, session, &observed, now_ms())
            .expect("the file exists")
    };
    let (first, second) = (keep("s1"), keep("s1"));
    assert_eq!(write(&handler, first), 1);
    assert_eq!(write(&handler, second), 0);
    assert_eq!(stored_paths(&handler, &project), [NOTES]);

    let late = keep("s2");
    handler
        .named_files
        .fill_session_for_test(&binding.kernel_project, "s2");
    assert_eq!(write(&handler, late), 0);
    assert_eq!(stored_paths(&handler, &project), [NOTES]);
}

/// A session's second write of a path replays the first: the domain holds one row for the
/// session and the path, with the first write's time.
#[tokio::test]
async fn a_second_write_of_a_path_leaves_the_first_record() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let store = handler.kernel.kernel_store().unwrap();
    let binding = session_binding(&project, "s1");
    for used_ms in [1_000, 2_000] {
        named_files::record(
            &store,
            &binding.kernel_project,
            "s1",
            NOTES,
            used_ms,
            Instant::now() + Duration::from_secs(5),
        )
        .unwrap();
    }
    let records = stored_records(&handler, &project);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].1["used_ms"], 1_000);
}

/// A caller of `kernel.commit` changes no named-file record and takes none of the recorder's
/// ids: an insert into the domain, a decision, an observation, or a successor under a
/// record's id prefixes or the domain's object id, a replacement, a retirement, and a
/// disposition of a record are each refused as invalid input, and the record stays as the
/// daemon wrote it. Artifact ingest refuses an artifact under one of the ids, in the domain,
/// or with the recorder's source kind, and stages nothing for it.
#[tokio::test]
async fn a_kernel_caller_changes_no_named_file_record() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    let said = format!("Read {NOTES} first.");
    assert_eq!(
        turn(&handler, &project, "s1", &said, read("a1", 2, NOTES)),
        1
    );
    let before = stored_records(&handler, &project);
    let store = handler.kernel.kernel_store().unwrap();
    let binding = session_binding(&project, "reader");
    let record = kernel_routes::read::read_visible_within(
        &store,
        &binding.kernel_project,
        kernel::Surface::ExplicitSearch,
        Some(store.tip().unwrap()),
        kernel_routes::read::RowSelection::DomainDecisions("named-files"),
        (10, 1 << 20),
    )
    .unwrap()
    .rows[0]
        .object
        .object_id
        .clone();
    assert!(record.starts_with("nfu_"), "{record}");
    let spec = |object_id: &str, decision_id: &str, domain: &str, revision: i64| {
        json!({
            "decision_id": decision_id,
            "object_id": object_id,
            "domain_id": domain,
            "decision_kind": "PROJECT_RULES",
            "payload": {"summary": "docs/forged.md", "rationale": "{}"},
            "source_id": "memory-lineage",
            "source_revision": revision,
        })
    };
    let observation = |object_id: &str, observation_id: &str| {
        json!({"op": "insert_observation", "spec": {
            "observation_id": observation_id,
            "object_id": object_id,
            "domain_id": "memory",
            "observation_kind": "code_present",
            "payload": {"summary": "code present", "classification": "code_present"},
            "observed_at": 1,
            "dependencies": [
                {"dependency_object_id": "mem-first", "dependency_kind": "implements"}
            ],
            "source_id": "memory-lineage",
            "source_revision": 1,
        }})
    };
    let commit = |key: &'static str, operation: Value| {
        let request = kernel_route_fixtures::commit_request(
            &project,
            "writer",
            key,
            vec![operation],
            Vec::new(),
        );
        let handler = &handler;
        async move {
            tool_body(
                handler
                    .dispatch_value_for_test(test_route(WRITER), request)
                    .await,
            )
        }
    };
    // Two ordinary memories of one lineage, for the replacements below.
    for (key, object_id, revision) in [("first", "mem-first", 1), ("second", "mem-second", 2)] {
        let written = commit(
            key,
            json!({"op": "insert_decision",
                   "spec": spec(object_id, &format!("dec-{object_id}"), "memory", revision)}),
        )
        .await;
        assert_eq!(written["state"]["kind"], "available", "{key}: {written}");
    }
    for (key, operation) in [
        (
            "insert-into-domain",
            json!({"op": "insert_decision",
                   "spec": spec("forged", "dec-forged", "named-files", 1)}),
        ),
        (
            "insert-object-prefix",
            json!({"op": "insert_decision", "spec": spec("nfu_forged", "dec-forged", "memory", 1)}),
        ),
        (
            "insert-decision-prefix",
            json!({"op": "insert_decision", "spec": spec("forged", "dnf_forged", "memory", 1)}),
        ),
        (
            "insert-domain-object",
            json!({"op": "insert_decision",
                   "spec": spec("domain:named-files", "dec-forged", "memory", 1)}),
        ),
        (
            "insert-domain-row-prefix",
            json!({"op": "insert_decision", "spec": spec("nfd_0", "dec-forged", "memory", 1)}),
        ),
        (
            "successor-object-prefix",
            json!({"op": "supersede_decision", "replaced_object_id": "mem-first",
                   "spec": spec("nfu_forged", "dec-forged", "memory", 2)}),
        ),
        (
            "successor-decision-prefix",
            json!({"op": "supersede_decision", "replaced_object_id": "mem-first",
                   "spec": spec("mem-second", "dnf_forged", "memory", 2)}),
        ),
        (
            "observation-object-prefix",
            observation("nfu_forged", "observation-forged"),
        ),
        (
            "observation-id-prefix",
            observation("observation-object-forged", "dnf_forged"),
        ),
        (
            "observation-domain-object",
            observation("domain:named-files", "observation-forged"),
        ),
        // An ordinary memory folded into its live successor, with the spec naming the
        // domain: the domain check alone refuses it.
        (
            "fold-into-domain",
            json!({"op": "supersede_decision", "replaced_object_id": "mem-first",
                   "spec": spec("mem-second", "dec-mem-second", "named-files", 2)}),
        ),
        // A record as the predecessor of an ordinary successor whose revision does not
        // advance: the target check answers before the revision check.
        (
            "replace-record",
            json!({"op": "supersede_decision", "replaced_object_id": record,
                   "spec": spec("mem-third", "dec-mem-third", "memory", 1)}),
        ),
        (
            "retire-record",
            json!({"op": "retire_decision", "object_id": record}),
        ),
        (
            "mark-record-stale",
            json!({"op": "disposition", "object_id": record, "event": "mark_stale"}),
        ),
    ] {
        let refused = commit(key, operation).await;
        assert_eq!(refused["state"]["kind"], "invalid", "{key}: {refused}");
        assert_eq!(
            refused["state"]["reason"], "invalid_input",
            "{key}: {refused}"
        );
    }
    // The same observation under ordinary ids commits.
    let observed = commit(
        "observation-ordinary",
        observation("observation-object-1", "observation-1"),
    )
    .await;
    assert_eq!(observed["state"]["kind"], "available", "{observed}");
    for (upload, field, value) in [
        ("ingest-object-prefix", "object_id", "nfu_forged"),
        ("ingest-domain-object", "object_id", "domain:named-files"),
        ("ingest-domain-row-prefix", "object_id", "nfd_3"),
        ("ingest-domain", "domain_id", "named-files"),
        ("ingest-source-kind", "source_kind", "named_file_recorder"),
        ("ingest-verifier-prefix", "object_id", "verattest:forged"),
        ("ingest-witness-prefix", "object_id", "verwitnessobj:forged"),
        ("ingest-verifier-kind", "source_kind", "verifier"),
    ] {
        let mut begin =
            kernel_route_fixtures::ingest_begin_request(&project, "writer", upload, b"text", 1);
        begin["request"][field] = json!(value);
        let refused = tool_body(
            handler
                .dispatch_value_for_test(test_route(WRITER), begin)
                .await,
        );
        assert_eq!(refused["state"]["kind"], "invalid", "{upload}: {refused}");
        assert_eq!(
            refused["state"]["reason"], "invalid_input",
            "{upload}: {refused}"
        );
    }
    assert_eq!(handler.staging_budget_for_test(), (0, 0));
    // The same fold with the memory domain commits.
    let folded = commit(
        "fold-in-memory",
        json!({"op": "supersede_decision", "replaced_object_id": "mem-first",
               "spec": spec("mem-second", "dec-mem-second", "memory", 2)}),
    )
    .await;
    assert_eq!(folded["state"]["kind"], "available", "{folded}");
    assert_eq!(stored_records(&handler, &project), before);
    assert_eq!(delivered_paths(&handler, &project, "reader"), [NOTES]);
}

/// The element counts the rows that carry the recorder's source kind. A row of the domain
/// under another source kind, with a record's kind, source id, and rationale, is no record.
#[tokio::test]
async fn the_element_lists_only_rows_of_the_recorders_source_kind() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    let store = handler.kernel.kernel_store().unwrap();
    let binding = session_binding(&project, "reader");
    named_files::NamedFiles::record_of_another_kind_for_test(
        &store,
        &binding.kernel_project,
        "s1",
        "docs/plan.md",
    );
    assert_eq!(stored_paths(&handler, &project), ["docs/plan.md"]);
    assert!(delivered_lines(&handler, &project, "reader").is_empty());
    named_files::record(
        &store,
        &binding.kernel_project,
        "s1",
        NOTES,
        1_000,
        Instant::now() + Duration::from_secs(5),
    )
    .unwrap();
    assert_eq!(delivered_paths(&handler, &project, "reader"), [NOTES]);
}

/// Among `named-files` rows with the recorder's source kind, source id, and decision kind,
/// a record requires `used_ms` in its rationale. A pass's composition stays available and
/// lists the files of the records alone.
#[tokio::test]
async fn a_row_with_the_recorders_fields_and_another_rationale_is_no_record() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    let store = handler.kernel.kernel_store().unwrap();
    let binding = session_binding(&project, "reader");
    let bound = &binding.kernel_project;
    let id = "nfu_another_rationale";
    store
        .commit(kernel_route_fixtures::intent(id), |envelope| {
            kernel_route_fixtures::ensure_domain(envelope, "named-files")?;
            let (mut ready, mut domains, mut refusal) = (false, HashSet::new(), None);
            kernel_routes::commit::ensure_scope(
                envelope,
                bound,
                &mut ready,
                &mut domains,
                &mut refusal,
            )?;
            let mut spec = kernel_route_fixtures::decision_spec_in_domain(
                id,
                &bound.scope_id(),
                "named-files",
                "named_file_use",
                "docs/plan.md",
            );
            spec.source_kind = named_files::SOURCE_KIND.to_string();
            spec.source_id = "named_file_use".to_string();
            spec.payload.rationale =
                json!({"source": "named_file_use", "session": "s1"}).to_string();
            envelope.insert_decision(spec)?;
            kernel_routes::commit::admit(
                envelope,
                id,
                (
                    kernel::SourceClass::ModelInference,
                    kernel::TaintClass::AssistantInference,
                ),
            )?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(stored_paths(&handler, &project), ["docs/plan.md"]);
    let read = canonical_memory::read_project_memory(
        &handler.kernel,
        bound,
        "reader",
        binding.config.memory_budget_tokens,
    );
    assert!(
        matches!(read, canonical_memory::CanonicalMemoryRead::Available(_)),
        "the composition is available"
    );
    assert!(delivered_lines(&handler, &project, "reader").is_empty());
    named_files::record(
        &store,
        bound,
        "s2",
        NOTES,
        1_000,
        Instant::now() + Duration::from_secs(5),
    )
    .unwrap();
    let lines = delivered_lines(&handler, &project, "reader");
    assert_eq!(paths_of(&lines), [NOTES]);
    assert!(lines[0].contains("1 earlier session,"), "{lines:?}");
}

/// A summarizer firing composes its prompt's block from the project's facts, whether the
/// pass read a block for its messages or the firing reads its own: the prompt holds the
/// project's rule and no named file, while the pass's own read lists the file. The budget
/// leaves one fact out of either read, so the prompt's block ends with the `ALSO_IN_MEMORY`
/// element that read composed.
#[tokio::test(flavor = "current_thread")]
async fn a_summarizer_prompt_holds_the_facts_and_no_named_file() {
    // An eighth of the budget holds the `NAMED_FILES` note and one line.
    let config = || DaemonConfig {
        memory_budget_tokens: 2_000.0,
        ..default_test_config()
    };
    const ELEMENT: &str = "\nfurther statements of the user\n</ALSO_IN_MEMORY>\n";
    // The pass's read and the summarizer's own facts-only read both number the
    // prompt's lines exactly when the binding numbers the block and its harness
    // is opencode; the other two bindings keep the ids.
    for (numbered, harness) in [
        (false, "opencode"),
        (true, "opencode"),
        (true, "daemon-test"),
    ] {
        let (mut pinned_revision, mut facts_only_revision) = (None, None);
        for auto_inject in [false, true] {
            let producer = Arc::new(ProducerState::default());
            let (handler, _store, _dir, project) =
                handler_with_store_and_kernel(Arc::clone(&producer), config()).await;
            std::fs::create_dir_all(project.join("docs")).unwrap();
            std::fs::write(project.join(NOTES), BODY).unwrap();
            let kernel = handler.kernel.kernel_store().unwrap();
            let session = binding_with_harness(project.to_str().unwrap(), harness, "ses");
            named_files::record(
                &kernel,
                &session.kernel_project,
                "s1",
                NOTES,
                1_000,
                Instant::now() + Duration::from_secs(5),
            )
            .unwrap();
            kernel_route_fixtures::commit_verified_memory(
                &kernel,
                "rule",
                "mem-rule",
                &session.kernel_project.scope_id(),
                "PROJECT_RULES",
                "Keep the public contract.",
            );
            // A fact of more tokens than the whole budget: either read leaves it out.
            kernel_route_fixtures::commit_verified_memory(
                &kernel,
                "long",
                "mem-long",
                &session.kernel_project.scope_id(),
                "PROJECT_RULES",
                &"x ".repeat(3_000),
            );
            assert_eq!(delivered_paths(&handler, &project, "ses"), [NOTES]);
            handler.bind_route(
                test_route(7),
                SessionBinding {
                    config: DaemonConfig {
                        memory_auto_inject: auto_inject,
                        memory_numbered_block: numbered,
                        ..config()
                    },
                    ..session
                },
            );
            let response = call_transform(&handler, big_messages()).await;
            assert_eq!(response["history_summarizer"]["fired"], true, "{response}");
            // The served messages as JSON text, where a line break reads `\n`.
            let served = serde_json::to_string(&response["messages"]).unwrap();
            assert_eq!(
                served.contains("<NAMED_FILES note="),
                auto_inject,
                "{response}"
            );
            assert_eq!(
                served.contains(&ELEMENT.replace('\n', "\\n")),
                auto_inject,
                "{response}"
            );
            // The firing reports the read its prompt's block came from. With a pass read it is
            // that read, whose revision holds the file's line; without one it is the firing's own.
            let summarizers = &response["history_summarizer"]["project_memory"];
            assert_eq!(summarizers["kind"], "canonical", "{response}");
            if auto_inject {
                assert_eq!(
                    summarizers["revision"], response["project_memory"]["revision"],
                    "{response}"
                );
                pinned_revision = Some(summarizers["revision"].clone());
            } else {
                facts_only_revision = Some(summarizers["revision"].clone());
            }
            wait_for_count(&producer.starts, 1).await;
            let prompt = producer.prompts.lock().unwrap()[0].clone();
            if numbered && harness == "opencode" {
                assert!(
                    prompt.contains("\n1: Keep the public contract.\n")
                        && !prompt.contains("mem-rule"),
                    "{auto_inject}: {prompt}"
                );
            } else {
                assert!(
                    prompt.contains("mem-rule: Keep the public contract."),
                    "{prompt}"
                );
            }
            assert!(
                prompt.contains("<ALSO_IN_MEMORY note=\"")
                    && prompt.contains(&format!("{ELEMENT}</project-memory>")),
                "{auto_inject}: {prompt}"
            );
            assert!(
                !prompt.contains("NAMED_FILES")
                    && !prompt.contains(NOTES)
                    && !prompt.contains("mem-long"),
                "{auto_inject}: {prompt}"
            );
        }
        assert!(
            pinned_revision.is_some() && pinned_revision != facts_only_revision,
            "the pass's read lists the file, so its revision differs from the facts-only read's"
        );
    }
}

/// A summarizer read that no pass read serves sets aside no share of the budget for files:
/// it holds no `NAMED_FILES` line, and it keeps the facts the `NAMED_FILES` element displaces
/// from the pass's block.
#[tokio::test]
async fn the_facts_only_read_holds_no_named_file_and_the_facts_its_share_displaces() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let store = handler.kernel.kernel_store().unwrap();
    let binding = session_binding(&project, "reader");
    named_files::record(
        &store,
        &binding.kernel_project,
        "s1",
        NOTES,
        1_000,
        Instant::now() + Duration::from_secs(5),
    )
    .unwrap();
    for index in 0..200 {
        kernel_route_fixtures::commit_verified_memory(
            &store,
            &format!("fact-{index}"),
            &format!("mem-fact-{index:03}"),
            &binding.kernel_project.scope_id(),
            "PROJECT_RULES",
            &format!("Rule {index:02}: every handler of the service logs its request id once."),
        );
    }
    // An eighth of the budget holds the `NAMED_FILES` note and one line.
    let budget = 2_000.0;
    let rows_of = |read: canonical_memory::CanonicalMemoryRead| -> (usize, Vec<String>) {
        let rows = read.rows();
        (
            rows.iter()
                .filter(|row| row.category == memory_render::NAMED_FILES_SECTION)
                .count(),
            rows.iter()
                .filter(|row| row.category == "PROJECT_RULES")
                .map(|row| row.object_id.clone())
                .collect(),
        )
    };
    let (files, beside_the_file) = rows_of(canonical_memory::read_project_memory(
        &handler.kernel,
        &binding.kernel_project,
        "reader",
        budget,
    ));
    let (no_files, alone) = rows_of(canonical_memory::read_project_facts(
        &handler.kernel,
        &binding.kernel_project,
        "reader",
        budget,
        memory_render::RowHandle::ObjectId,
    ));
    assert_eq!((files, no_files), (1, 0));
    assert!(
        beside_the_file.len() < alone.len() && alone.len() < 200,
        "the `NAMED_FILES` element displaces a fact the facts-only read keeps: {} against {}",
        beside_the_file.len(),
        alone.len()
    );
    assert!(beside_the_file.iter().all(|id| alone.contains(id)));
    // The facts-only read of a numbered session charges and carries the
    // numbered handle, so its block holds at least the facts of ids.
    let numbered = canonical_memory::read_project_facts(
        &handler.kernel,
        &binding.kernel_project,
        "reader",
        budget,
        memory_render::RowHandle::Number,
    );
    assert_eq!(numbered.row_handle(), memory_render::RowHandle::Number);
    let (numbered_files, numbered_facts) = rows_of(numbered);
    assert_eq!(numbered_files, 0);
    assert!(
        numbered_facts.len() > alone.len(),
        "{} numbered facts against {} by id",
        numbered_facts.len(),
        alone.len()
    );
}

const WRITER: u16 = 31;
const READER: u16 = 32;

/// The Pi rows of a turn in which the user names the notes and, once `answered`, the agent
/// reads them. A `bashExecution` row, which the codec gives the user role, follows the read
/// and names another file.
fn pi_turn(answered: bool) -> Vec<Value> {
    let mut rows = vec![json!({ "id": "1a2b3c4d", "message": {
        "role": "user",
        "content": format!("The release steps are written down in {NOTES}. Follow them."),
        "timestamp": 1
    } })];
    if answered {
        rows.push(json!({ "id": "2b3c4d5e", "message": {
            "role": "assistant",
            "content": [{
                "type": "toolCall", "id": "call-1", "name": "read", "arguments": { "path": NOTES }
            }],
            "usage": {}, "stopReason": "toolUse", "timestamp": 2
        } }));
        rows.push(json!({ "id": "3c4d5e6f", "message": {
            "role": "toolResult", "toolCallId": "call-1", "toolName": "read",
            "content": [{ "type": "text", "text": BODY }], "isError": false, "timestamp": 3
        } }));
        rows.push(json!({ "id": "4d5e6f70", "message": {
            "role": "bashExecution", "command": "cat docs/plan.md", "output": "Plan.",
            "exitCode": 0, "cancelled": false, "truncated": false, "timestamp": 4
        } }));
    }
    rows
}

/// Sends `rows` as a Pi transform pass of `session` over its route. Returns the response, or
/// the code of the error the handler answered.
async fn serve_pi(
    handler: &Handler,
    channel: u16,
    session: &str,
    rows: &[Value],
) -> Result<Value, String> {
    serve_pi_with(handler, channel, session, rows, json!({})).await
}

/// [`serve_pi`] for a request that also carries `members`.
async fn serve_pi_with(
    handler: &Handler,
    channel: u16,
    session: &str,
    rows: &[Value],
    members: Value,
) -> Result<Value, String> {
    let shared: Vec<Arc<Value>> = rows.iter().cloned().map(Arc::new).collect();
    let messages = codec::pi::decode_pi_rows(&shared).unwrap().messages;
    let mut request = request_with_usage(messages, 1_000, 200_000);
    request["serializer_profile"] = json!("pi");
    request["native_messages"] = json!(rows);
    request["session_id"] = json!(session);
    request["working_directory"] = json!("");
    let body = request.as_object_mut().unwrap();
    body.remove("base_revision");
    body.extend(members.as_object().unwrap().clone());
    match handler
        .handle_transform_applied_for_test(test_route(channel), request)
        .await
    {
        PreparedOutcome::Error { code, .. } => Err(code),
        served => Ok(tool_body(served)),
    }
}

/// The user named the file while capture was off, and the agent read it: no record, also once
/// capture is on again. A row that says no sure time of its input records nothing behind an off
/// time and as before without one: the message that a handler changed, whose row has no `type`,
/// and the one that the plugin could lay to no input. A file that is named ahead of the last change
/// of the user's own file has no record either, where no look met a no: that change, at 1,980, is over
/// by 2,000. There the message's own time speaks against it, also where nobody knows when it was typed.
/// A message that gives no time at all is taken.
#[tokio::test]
async fn a_file_that_was_named_while_capture_was_off_is_not_recorded() {
    let message = || json!({ "type": "message", "parentId": null });
    let with = |members: Value| {
        let mut row = message();
        let members = members.as_object().unwrap().clone();
        row.as_object_mut().unwrap().extend(members);
        row
    };
    for (since, changed, made_at, members, records) in [
        (Some(1), 0, Some(1), message(), 0),
        (Some(0), 0, Some(1), message(), 1),
        (Some(1), 0, Some(2), message(), 1),
        (Some(1), 0, Some(2), with(json!({ "typedAt": 1 })), 0),
        (Some(1), 0, Some(2), with(json!({ "typedAt": "1" })), 0),
        (Some(1), 0, Some(2), json!({}), 0),
        (None, 0, Some(2), json!({}), 1),
        (Some(1), 0, Some(3), with(json!({ "userTyped": false })), 0),
        (None, 0, Some(3), with(json!({ "userTyped": false })), 1),
        (
            Some(1),
            0,
            Some(3),
            with(json!({ "userTyped": false, "typedAt": 2 })),
            1,
        ),
        (None, 1_980, Some(2_000), message(), 0),
        (None, 1_980, Some(2_001), message(), 1),
        (None, 1_980, Some(2_000), json!({}), 0),
        (None, 1_980, Some(2_000), with(json!({ "typedAt": "1" })), 0),
        (None, 1_980, Some(2_001), json!({}), 1),
        (None, 1_980, None, json!({}), 1),
    ] {
        let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
        handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
        let store = handler.store().unwrap();
        let mark = memory_store::CaptureMark {
            on_since_ms: since,
            ..Default::default()
        };
        store.keep_capture_mark(mark).unwrap();
        let mut turn = pi_turn(true);
        let said = turn[0]["message"].as_object_mut().unwrap();
        said.remove("timestamp");
        said.extend(made_at.map(|at| ("timestamp".to_owned(), json!(at))));
        let changed_ms = &handler.capture_changed_ms;
        changed_ms.store(changed, std::sync::atomic::Ordering::SeqCst);
        let case = format!("since {since:?}, {changed}, made at {made_at:?}, {members}");
        let opener = turn[0].as_object_mut().unwrap();
        opener.extend(members.as_object().unwrap().clone());
        let served = serve_pi(&handler, WRITER, "writer", &turn).await.unwrap();
        assert_eq!(served["status"], "ok", "{served}");
        settle(&handler).await;
        assert_eq!(stored_records(&handler, &project).len(), records, "{case}");
    }
}

/// In a restored project a file that was named at the restore's time has no record, and one that was named behind it has
/// one. Rejects a recorder that asks the user's file alone since when it may read.
#[tokio::test]
async fn a_file_that_was_named_ahead_of_a_restore_is_not_recorded() {
    for (named_behind, records) in [(0, 0), (1, 1)] {
        let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
        handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
        let restored_at = memory_off_tests::restore_anew(&handler, &project).await;
        let mut turn = pi_turn(true);
        let opener = turn[0].as_object_mut().unwrap();
        opener.extend([
            ("type".to_owned(), json!("message")),
            ("parentId".to_owned(), Value::Null),
        ]);
        turn[0]["message"]["timestamp"] = json!(restored_at + named_behind);
        let served = serve_pi(&handler, WRITER, "writer", &turn).await.unwrap();
        assert_eq!(served["status"], "ok", "{served}");
        settle(&handler).await;
        let stored = stored_records(&handler, &project).len();
        assert_eq!(stored, records, "named {named_behind} ms behind it");
    }
}

/// A record that waits at the capture commit gate while a restore sets its time there is of a file that was named ahead of
/// that time, and nothing is written. Nothing is under an archive that stands either. Rejects a recorder that takes the
/// floor ahead of the gate.
#[tokio::test]
async fn a_file_that_waits_at_the_gate_goes_by_the_restore_behind_it() {
    for restored in [true, false] {
        let (mut handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
        handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
        let act = memory_off_tests::acts_at_the_gate(&mut handler, &project, restored);
        let served = serve_pi(&handler, WRITER, "writer", &pi_turn(true)).await;
        assert_eq!(served.unwrap()["status"], "ok");
        settle(&handler).await;
        act.join().unwrap();
        let stored = stored_records(&handler, &project).len();
        assert_eq!(stored, 0, "restored {restored}");
    }
}

/// Over the routes: a Pi session's passes show the user naming a file and the agent reading
/// it, the pass that shows the read records the file with the pass's time once its transform
/// has succeeded, and another session's served block lists the file. A pass the daemon
/// refuses records nothing: one refused before it is read, one refused when its window is
/// resolved, and one whose transform fails.
#[tokio::test]
async fn a_pi_turn_served_over_the_routes_is_recorded_and_delivered() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    for (channel, session) in [(WRITER, "writer"), (READER, "reader")] {
        handler.bind_route(test_route(channel), session_binding(&project, session));
    }
    let opened = serve_pi(&handler, WRITER, "writer", &pi_turn(false))
        .await
        .unwrap();
    assert_eq!(opened["status"], "ok", "{opened}");
    settle(&handler).await;
    assert!(stored_records(&handler, &project).is_empty());

    // A window that holds one row id twice is observed and then refused.
    let mut repeated = pi_turn(true);
    repeated.push(repeated[2].clone());
    let refused = serve_pi(&handler, WRITER, "writer", &repeated).await;
    assert_eq!(refused, Err("invalid_params".to_string()));
    settle(&handler).await;
    assert!(stored_records(&handler, &project).is_empty());

    // A window that follows an anchor the session's coverage does not hold is observed, shows
    // the read, and is refused when its window is resolved: the refused pass hands off nothing.
    let unknown = json!({ "boundary": { "mid": "1a2b3c4d", "sequence": 99 } });
    let refused = serve_pi_with(&handler, WRITER, "writer", &pi_turn(true), unknown)
        .await
        .unwrap();
    assert_eq!(refused["status"], "boundary_unknown", "{refused}");
    settle(&handler).await;
    assert!(stored_records(&handler, &project).is_empty());

    // A window that shows the read and resolves, and whose transform then refuses a result
    // no call of the window asked for, hands off nothing.
    let mut orphaned = pi_turn(true);
    orphaned.push(json!({ "id": "5e6f7081", "message": {
        "role": "toolResult", "toolCallId": "call-9", "toolName": "read",
        "content": [{ "type": "text", "text": "x" }], "isError": false, "timestamp": 5
    } }));
    let refused = serve_pi(&handler, WRITER, "writer", &orphaned).await;
    assert_eq!(refused, Err("transform_failed".to_string()));
    settle(&handler).await;
    assert!(stored_records(&handler, &project).is_empty());

    let before = now_ms();
    let served = serve_pi(&handler, WRITER, "writer", &pi_turn(true))
        .await
        .unwrap();
    assert_eq!(served["status"], "ok", "{served}");
    settle(&handler).await;
    let records = stored_records(&handler, &project);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].0, NOTES);
    assert_eq!(records[0].1["session"], "writer");
    assert!(
        (before..=now_ms()).contains(&records[0].1["used_ms"].as_i64().unwrap()),
        "{records:?}"
    );

    let served = serve_pi(&handler, READER, "reader", &pi_turn(false))
        .await
        .unwrap();
    assert_eq!(served["status"], "ok", "{served}");
    let served = serde_json::to_string(&served).unwrap();
    assert!(served.contains("<NAMED_FILES note="), "{served}");
    assert!(
        served.contains(&format!(
            "{NOTES} (the agent used it in 1 earlier session, last on "
        )),
        "{served}"
    );
    assert!(!served.contains("Tag the release"), "{served}");
}

/// A pass that carries `memory_enabled` as `false` records no named file; the same pass with no
/// member records the file its calls used.
#[tokio::test]
async fn a_pass_that_carries_memory_off_records_no_named_file() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    for (members, recorded) in [(json!({ "memory_enabled": false }), 0), (json!({}), 1)] {
        let served = serve_pi_with(&handler, WRITER, "writer", &pi_turn(true), members)
            .await
            .unwrap();
        assert_eq!(served["status"], "ok", "{served}");
        settle(&handler).await;
        assert_eq!(stored_records(&handler, &project).len(), recorded);
    }
}

/// Stores a memory under `id` with the shape capture gives a statement of the user that
/// session `session` made, or, with `captured` false, the same text as another writer's row.
/// Returns the commit that recorded it.
pub(super) fn store_statement(
    handler: &Handler,
    project: &Path,
    (id, session, text): (&str, &str, &str),
    captured: bool,
) -> i64 {
    let rationale =
        captured.then(|| json!({"source": "memory_capture", "session": session, "quote": text}));
    store_row(handler, project, (id, text), rationale)
}

/// Stores a statement as capture writes one again once a contest of it has settled: its
/// record names `stated_seq`, the commit that first recorded the statement. Returns the
/// commit that wrote the row.
fn store_settled_statement(
    handler: &Handler,
    project: &Path,
    (id, session, text): (&str, &str, &str),
    stated_seq: i64,
) -> i64 {
    let rationale = json!({
        "source": "memory_capture", "session": session, "quote": text, "stated_seq": stated_seq
    });
    store_row(handler, project, (id, text), Some(rationale))
}

/// Stores `text` as a statement of the user under `id`: with `rationale` a row of capture
/// that holds it, approved as capture approves one, and with none another writer's row.
/// Returns the commit that recorded it.
fn store_row(
    handler: &Handler,
    project: &Path,
    (id, text): (&str, &str),
    rationale: Option<Value>,
) -> i64 {
    let store = handler.kernel.kernel_store().unwrap();
    let bound = session_binding(project, "writer").kernel_project;
    let scope = bound.scope_id();
    store
        .commit(kernel_route_fixtures::intent(id), |envelope| {
            kernel_route_fixtures::ensure_domain(envelope, "memory")?;
            let (mut ready, mut domains, mut refusal) = (false, HashSet::new(), None);
            kernel_routes::commit::ensure_scope(
                envelope,
                &bound,
                &mut ready,
                &mut domains,
                &mut refusal,
            )?;
            let summary = format!("{}: {text}", memory_capture::USER_STATED);
            let mut spec =
                kernel_route_fixtures::memory_decision_spec(id, &scope, "PROJECT_RULES", &summary);
            let Some(rationale) = &rationale else {
                envelope.insert_decision(spec)?;
                kernel_route_fixtures::verify_decision(envelope, id)?;
                return Ok(String::new());
            };
            spec.source_id = memory_capture::CAPTURE_SOURCE_ID.to_string();
            spec.source_kind = "assistant".to_string();
            spec.payload.rationale = rationale.to_string();
            envelope.insert_decision(spec)?;
            // The memory is approved as capture approves one: on a statement record
            // admitted as explicit user text.
            kernel_routes::commit::ensure_domain(envelope, "user-statements", &mut domains)?;
            let statement = format!("stm_{id}");
            let mut record = kernel_route_fixtures::decision_spec_in_domain(
                &statement,
                &scope,
                "user-statements",
                "adr_accepted",
                &summary,
            );
            record.source_kind = "user".to_string();
            envelope.insert_decision(record)?;
            kernel_routes::commit::accept_statement(envelope, &statement)?;
            kernel_routes::commit::admit_capture(envelope, id, Some(&statement))?;
            Ok(String::new())
        })
        .unwrap();
    store.tip().unwrap()
}

/// The facts of the block a pass of `session` reads, each as its id and its line's text with the mark behind it.
fn delivered_facts(handler: &Handler, project: &Path, session: &str) -> Vec<(String, String)> {
    let binding = session_binding(project, session);
    let mut facts: Vec<(String, String)> = canonical_memory::read_project_memory(
        &handler.kernel,
        &binding.kernel_project,
        session,
        binding.config.memory_budget_tokens,
    )
    .rows()
    .iter()
    .filter(|row| row.category == "PROJECT_RULES")
    .map(|row| (row.object_id.clone(), row.text_and_mark()))
    .collect();
    facts.sort();
    facts
}

pub(super) fn record_use(handler: &Handler, project: &Path, session: &str, path: &str) {
    named_files::record(
        &handler.kernel.kernel_store().unwrap(),
        &session_binding(project, session).kernel_project,
        session,
        path,
        86_400_000,
        Instant::now() + Duration::from_secs(5),
    )
    .unwrap();
}

/// The records of the files are read under caps of their own. A read that those cut short while it
/// reached each fact still proves that a statement was withdrawn, and says nothing of one that stands.
#[tokio::test]
async fn a_read_that_cuts_the_files_alone_short_disproves_a_withdrawn_statement() {
    let (handler, _dir, project) = project_with(&[("src/a.rs", "a"), ("src/b.rs", "b")]).await;
    let bound = session_binding(&project, "child").kernel_project;
    let read =
        || match canonical_memory::read_project_memory(&handler.kernel, &bound, "child", 4_000.0) {
            canonical_memory::CanonicalMemoryRead::Available(read) => read,
            canonical_memory::CanonicalMemoryRead::Withheld(outcome) => panic!("{outcome:?}"),
        };
    for (id, text) in [("mem_kept", "Use pnpm."), ("mem_gone", "Never use npm.")] {
        store_statement(&handler, &project, (id, "writer", text), false);
    }
    for (session, path) in [("s1", "src/a.rs"), ("s2", "src/b.rs")] {
        record_use(&handler, &project, session, path);
    }
    let whole = read();
    assert!(!whole.truncated());
    let served = whole.memory_inventory();
    assert_eq!(served.lines.len(), 2);

    let of_files = canonical_memory::Capped::NamedFiles;
    canonical_memory::cap_for_test(of_files, &bound, (1, 1 << 20));
    let cut = read();
    assert!(
        cut.truncated(),
        "the cap cuts the records of the files short"
    );
    assert!(!cut.disproves(&served), "both statements stand");

    block_order_tests::withdraw(&handler, "mem_gone");
    let cut = read();
    assert!(cut.truncated());
    let facts = delivered_facts(&handler, &project, "child");
    assert_eq!(facts.len(), 1, "the read of the facts is whole: {facts:?}");
    assert!(cut.disproves(&served));

    // The control: a read whose own cap leaves a fact out proves nothing.
    store_statement(
        &handler,
        &project,
        ("mem_new", "writer", "Use Hugo."),
        false,
    );
    canonical_memory::cap_reads_for_test(&bound, (1, 1 << 20));
    assert!(!read().disproves(&served));
}

const USED: &str = "(the agent used it in 1 earlier session, last on 1970-01-02";

#[tokio::test]
async fn openat2_refusal_preserves_named_file_recording_delivery_and_commit_time() {
    use crate::confined_path::with_test_openat2;
    use named_files::change_fixtures::{check_out, commit, repository_at};

    let (handler, _dir, project) = project_with(&[]).await;
    let repo = repository_at(&project);
    let files = [
        ("Guide.md", "Keep the release notes current.\n"),
        ("docs/Plan.md", "Plan.\n"),
    ];
    let tip = commit(&repo, 1_772_357_400, &[], &files);
    check_out(&project, tip, &files);
    let guide = std::fs::File::open(project.join("Guide.md")).unwrap();
    guide
        .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1_000_000_000))
        .unwrap();

    // Both the production record filter and block composition run on this thread.
    with_test_openat2(
        || Err(rustix::io::Errno::NOSYS),
        || {
            assert_eq!(
                turn(
                    &handler,
                    &project,
                    "s1",
                    "Read Guide.md and docs/Plan.md.",
                    read("a1", 2, "Guide.md")
                        .into_iter()
                        .chain(read("a2", 4, "docs/Plan.md"))
                ),
                1
            );
            assert_eq!(stored_paths(&handler, &project), ["Guide.md"]);
            record_use(&handler, &project, "s0", "docs/Plan.md");
            let lines = delivered_lines(&handler, &project, "s2");
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(lines[0].starts_with("Guide.md ("), "{lines:?}");
            assert!(
                lines[0].ends_with("; last changed 2026-03-01T09:30Z)"),
                "{lines:?}"
            );
        },
    );
}

/// A listed file that HEAD holds with the bytes on disk shows the minute of the commit that
/// gave it those bytes, whatever later commits changed. A file edited since its commit, and a
/// file HEAD does not hold, show the minute the file system holds for them, with `on disk`.
#[tokio::test]
async fn a_line_gives_the_files_last_commit_or_its_time_on_disk() {
    use named_files::change_fixtures::{check_out, commit, repository_at};
    let (handler, _dir, project) = project_with(&[]).await;
    let repo = repository_at(&project);
    // 2026-03-01T09:30:00Z and 2026-03-05T16:45:59Z.
    let (first, second) = (1_772_357_400, 1_772_729_159);
    let guide = ("docs/guide.md", "Wrap lines at 100 columns.\n");
    let script = ("tools/check.sh", "exit 0\n");
    let base = commit(&repo, first, &[], &[guide, script]);
    let later = [guide, ("tools/check.sh", "exit 1\n"), ("README.md", "r\n")];
    let tip = commit(&repo, second, &[base], &later);
    check_out(&project, tip, &later);
    std::fs::write(project.join("README.md"), "edited since its commit\n").unwrap();
    std::fs::write(project.join("notes.txt"), "held by no commit\n").unwrap();
    for path in ["docs/guide.md", "tools/check.sh", "README.md", "notes.txt"] {
        record_use(&handler, &project, "s1", path);
    }
    assert_eq!(
        delivered_lines(&handler, &project, "reader"),
        [
            format!(
                "README.md {USED}{})",
                changed_on_disk(&project, "README.md")
            ),
            format!("docs/guide.md {USED}; last changed 2026-03-01T09:30Z)"),
            format!(
                "notes.txt {USED}{})",
                changed_on_disk(&project, "notes.txt")
            ),
            format!("tools/check.sh {USED}; last changed 2026-03-05T16:45Z)"),
        ]
    );
}

/// The block's revision reads a `NAMED_FILES` line up to its last-change clause: an edit of a
/// listed file changes the line and leaves the revision, and a file that leaves the block
/// changes the revision.
#[tokio::test]
async fn an_edit_of_a_listed_file_changes_its_line_and_leaves_the_revision() {
    let (handler, _dir, project) =
        project_with(&[(NOTES, BODY), ("docs/plan.md", "Plan.\n")]).await;
    record_use(&handler, &project, "s1", NOTES);
    record_use(&handler, &project, "s1", "docs/plan.md");
    let binding = session_binding(&project, "reader");
    let read = || {
        let read = canonical_memory::read_project_memory(
            &handler.kernel,
            &binding.kernel_project,
            "reader",
            binding.config.memory_budget_tokens,
        );
        let lines: Vec<String> = read.rows().iter().map(|row| row.content.clone()).collect();
        (read.revision().unwrap(), lines)
    };
    let (revision, lines) = read();
    assert_eq!(lines.len(), 2, "{lines:?}");
    // The file is written again with a modification time of 2001-09-09T01:46:40Z.
    let earlier = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    let file = std::fs::File::options()
        .write(true)
        .open(project.join(NOTES))
        .unwrap();
    file.set_modified(earlier).unwrap();
    drop(file);
    let (edited_revision, edited) = read();
    assert_eq!(
        edited[1],
        format!("{NOTES} {USED}; last changed 2001-09-09T01:46Z on disk)")
    );
    assert_ne!(edited[1], lines[1]);
    assert_eq!(edited[0], lines[0]);
    assert_eq!(edited_revision, revision);
    std::fs::remove_file(project.join(NOTES)).unwrap();
    let (removed_revision, removed) = read();
    assert_eq!(removed, lines[..1]);
    assert_ne!(removed_revision, revision);
}

/// A block that lists a file gives the minute each statement of the user was first recorded,
/// from the commit log. A row of another writer whose text opens the same way, and the facts
/// of a block that lists no file, stay as stored. The read that serves a summarizer no pass
/// read serves gives no statement such a time.
#[tokio::test]
async fn a_block_that_lists_a_file_dates_the_users_statements() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let store = handler.kernel.kernel_store().unwrap();
    let tabs = "Indent with tabs.";
    let width = "Wrap lines at 100 columns.";
    let tabs_seq = store_statement(&handler, &project, ("mem-tabs", "s1", tabs), true);
    let width_seq = store_statement(&handler, &project, ("mem-width", "s2", width), true);
    store_statement(
        &handler,
        &project,
        ("mem-other", "s1", "Tag every release."),
        false,
    );
    let stored = [
        (
            "mem-other".to_owned(),
            "User stated: Tag every release.".to_owned(),
        ),
        ("mem-tabs".to_owned(), format!("User stated: {tabs}")),
        ("mem-width".to_owned(), format!("User stated: {width}")),
    ];
    assert_eq!(delivered_facts(&handler, &project, "reader"), stored);

    record_use(&handler, &project, "s1", NOTES);
    let minute = |commit_seq: i64| {
        let at = store.commit_recorded_at(commit_seq).unwrap().unwrap();
        chrono::DateTime::from_timestamp_millis(at)
            .unwrap()
            .format("%Y-%m-%dT%H:%MZ")
            .to_string()
    };
    let binding = session_binding(&project, "reader");
    let mut lines: Vec<String> = canonical_memory::read_project_memory(
        &handler.kernel,
        &binding.kernel_project,
        "reader",
        binding.config.memory_budget_tokens,
    )
    .rows()
    .iter()
    .filter(|row| row.category == "PROJECT_RULES")
    .map(memory_render::render_memory_line)
    .collect();
    lines.sort();
    assert_eq!(
        lines,
        [
            "mem-other: User stated: Tag every release.".to_owned(),
            format!("mem-tabs [{}]: User stated: {tabs}", minute(tabs_seq)),
            format!("mem-width [{}]: User stated: {width}", minute(width_seq)),
        ]
    );
    // The session that made a statement is delivered neither it nor its time.
    assert_eq!(
        delivered_facts(&handler, &project, "s2")
            .iter()
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>(),
        ["mem-other", "mem-tabs"]
    );
    let mut facts_alone: Vec<(String, String)> = canonical_memory::read_project_facts(
        &handler.kernel,
        &binding.kernel_project,
        "reader",
        binding.config.memory_budget_tokens,
        memory_render::RowHandle::ObjectId,
    )
    .rows()
    .iter()
    .map(|row| (row.object_id.clone(), row.text_and_mark()))
    .collect();
    facts_alone.sort();
    assert_eq!(facts_alone, stored);
}

/// Each statement takes as its mark the minute of the commit that first recorded it: its own
/// commit, or the commit its settled record names, whenever its row was written. A statement
/// with another mark keeps that one, of a contest and of a replaced value alike, and a statement
/// whose commit has no time and a row of another writer take none.
#[tokio::test]
async fn a_statement_is_dated_by_the_commit_that_first_recorded_it() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let store = handler.kernel.kernel_store().unwrap();
    let tabs = "Indent with tabs.";
    let width = "Wrap lines at 100 columns.";
    let tabs_seq = store_statement(&handler, &project, ("mem-tabs", "s1", tabs), true);
    let width_seq = store_statement(&handler, &project, ("mem-width", "s2", width), true);
    let other = ("mem-other", "s1", "Tag every release.");
    store_statement(&handler, &project, other, false);
    store_statement(
        &handler,
        &project,
        ("mem-late", "s3", "Pin versions."),
        true,
    );
    store_statement(&handler, &project, ("mem-marked", "s3", "Sign tags."), true);
    let replacing = ("mem-replacing", "s3", "Cut on Tuesdays.");
    store_statement(&handler, &project, replacing, true);
    // A row written again after a contest settled names the commit that first recorded
    // its statement.
    let settled_seq = store_settled_statement(
        &handler,
        &project,
        ("mem-settled", "ses", "Squash merges."),
        tabs_seq,
    );
    assert!(settled_seq > width_seq && width_seq > tabs_seq);

    let binding = session_binding(&project, "reader");
    let mut response = canonical_memory::read_other_sessions(
        &store,
        &binding.kernel_project,
        &[Some("reader")],
        store.tip().unwrap(),
        (1_000, 1 << 20),
    )
    .unwrap();
    let statements = named_files::user_statements(&response);
    let marked = " (stated 2026-01-05; contested 2026-02-01 by m: \"x\")";
    let replaced = " (stated 2026-01-05; it replaces a value recorded 2026-01-02 that the user had not stated)";
    response.line_marks = HashMap::from([
        ("mem-marked".to_owned(), marked.to_owned()),
        ("mem-replacing".to_owned(), replaced.to_owned()),
    ]);
    // 2026-03-01T09:30Z, two hours later, and four hours later. No time is held for the
    // commits of the statement `mem-late` and of the two marked ones.
    let first_ms = 1_772_357_400_000;
    let times = HashMap::from([
        (tabs_seq, first_ms),
        (width_seq, first_ms + 7_200_000),
        (settled_seq, first_ms + 14_400_000),
    ]);
    named_files::mark_recorded(&mut response, &statements, &times);
    let shown = |response: &kernel_routes::read::ReadResponse| -> Vec<(String, String)> {
        let mut marks: Vec<_> = response.line_marks.clone().into_iter().collect();
        marks.sort();
        marks
    };
    let entry = |id: &str, mark: &str| (id.to_owned(), mark.to_owned());
    let mut expected = vec![
        entry("mem-marked", marked),
        entry("mem-replacing", replaced),
        entry("mem-settled", " [2026-03-01T09:30Z]"),
        entry("mem-tabs", " [2026-03-01T09:30Z]"),
        entry("mem-width", " [2026-03-01T11:30Z]"),
    ];
    assert_eq!(shown(&response), expected);

    // With a time for every commit the marked ones keep their marks.
    let every = HashMap::from_iter((1..=store.tip().unwrap()).map(|seq| (seq, first_ms)));
    named_files::mark_recorded(&mut response, &statements, &every);
    expected.insert(0, entry("mem-late", " [2026-03-01T09:30Z]"));
    assert_eq!(shown(&response), expected);
}

/// The read that finds a file dates the statements, also where the budget then admits no line of the file. A statement
/// whose first commit has no time in the log takes no mark, and one with a lead stands with both of its spans.
#[tokio::test]
async fn a_statement_keeps_its_minute_where_the_budget_admits_no_file_and_none_without_a_time() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let tabs_seq = store_statement(
        &handler,
        &project,
        ("mem-tabs", "s1", "Indent with tabs."),
        true,
    );
    let rationale = json!({
        "source": "memory_capture", "session": "s2", "lead": "Asked about tags", "stated_seq": 0
    });
    let store = handler.kernel.kernel_store().unwrap();
    assert_eq!(store.commit_recorded_at(0).unwrap(), None);
    store_row(
        &handler,
        &project,
        ("mem-led", "Yes, always."),
        Some(rationale),
    );
    record_use(&handler, &project, "s1", NOTES);

    let budget = 200.0;
    let named = delivered_lines(&handler, &project, "reader");
    assert_eq!(named.len(), 1, "{named:?}");
    let within = delivered_lines_within(&handler, &project, "reader", budget);
    assert_eq!(within, Vec::<String>::new());
    let binding = session_binding(&project, "reader");
    let read = canonical_memory::read_project_memory(
        &handler.kernel,
        &binding.kernel_project,
        "reader",
        budget,
    );
    let facts = read
        .rows()
        .iter()
        .filter(|row| row.category == "PROJECT_RULES");
    let mut lines: Vec<String> = facts.map(memory_render::render_memory_line).collect();
    lines.sort();
    let at = store.commit_recorded_at(tabs_seq).unwrap().unwrap();
    let at = chrono::DateTime::from_timestamp_millis(at).unwrap();
    assert_eq!(
        lines,
        [
            "mem-led: User stated: Asked about tags […] Yes, always.".to_owned(),
            format!(
                "mem-tabs [{}]: User stated: Indent with tabs.",
                at.format("%Y-%m-%dT%H:%MZ")
            ),
        ]
    );
}

/// The registry row under `id`, as its kind and its domain, when the registry holds one.
fn registered(handler: &Handler, id: &str) -> Option<(String, String)> {
    let store = handler.kernel.kernel_store().unwrap();
    let (_, states) = store.object_states(&[id.to_owned()]).unwrap();
    states[0].as_ref().map(|state| {
        (
            state.object.object_kind.clone(),
            state.object.domain_id.clone(),
        )
    })
}

/// A store that holds another writer's row under the id `domain:named-files`, which a caller
/// could store before the id was reserved, records a use all the same: the domain's row
/// takes the first free id under `nfd_`, the older rows stay as they were, and a later
/// session's block lists the file. A store that holds a row under every id the domain's row
/// can take records nothing.
#[tokio::test]
async fn a_store_that_holds_a_row_under_the_domains_id_still_records() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let memory = Some(("decision".to_owned(), "memory".to_owned()));
    for older in ["domain:named-files", "nfd_0"] {
        store_statement(&handler, &project, (older, "s0", "An older row."), false);
        assert_eq!(registered(&handler, older), memory);
    }
    assert_eq!(registered(&handler, "nfd_1"), None);
    let said = format!("Read {NOTES} first.");
    assert_eq!(
        turn(&handler, &project, "s1", &said, read("a1", 2, NOTES)),
        1
    );
    assert_eq!(stored_paths(&handler, &project), [NOTES]);
    assert_eq!(delivered_paths(&handler, &project, "reader"), [NOTES]);
    assert_eq!(
        registered(&handler, "nfd_1"),
        Some(("domain".to_owned(), "named-files".to_owned()))
    );
    for older in ["domain:named-files", "nfd_0"] {
        assert_eq!(registered(&handler, older), memory, "{older}");
    }
    let facts = delivered_facts(&handler, &project, "reader");
    assert_eq!(facts.len(), 2, "{facts:?}");
    // A second session's use is recorded in the domain the first registered.
    assert_eq!(
        turn(&handler, &project, "s2", &said, read("a1", 2, NOTES)),
        1
    );
    assert_eq!(registered(&handler, "nfd_2"), None);

    let (full, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let taken = (0..8).map(|index| format!("nfd_{index}"));
    for older in std::iter::once("domain:named-files".to_owned()).chain(taken) {
        store_statement(&full, &project, (&older, "s0", "An older row."), false);
    }
    assert_eq!(turn(&full, &project, "s1", &said, read("a1", 2, NOTES)), 0);
    assert!(stored_records(&full, &project).is_empty());
}

/// The child's stderr is a pipe whose read end is closed before it starts, so the report of the
/// commit failure is refused. `write` still answers, and `capture_commit_gate` stays unpoisoned.
/// The same child beside a stderr that is read reports the failure, so the refused report was made:
/// a `write` that reports nothing passes the child whose reports are refused and fails the one
/// whose reports are read.
#[tokio::test]
async fn a_failed_write_answers_where_its_report_is_refused() {
    const CHILD: &str = "EIDNARA_NAMED_FILE_REPORT_TEST_CHILD";
    const READ: &str = "its reports are read";
    const END: &str = "end of the child's reports";
    if std::env::var_os(CHILD).is_none() {
        // libtest's exact test name starts at the first module after the crate name in `module_path!()`.
        let module = module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest);
        let child = |role: &str| {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            child
                .arg("--exact")
                .arg(format!(
                    "{module}::{}",
                    stringify!(a_failed_write_answers_where_its_report_is_refused)
                ))
                .arg("--nocapture")
                .env(CHILD, role);
            child
        };
        let mut shown = child(READ)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut log = std::io::BufReader::new(shown.stderr.take().unwrap());
        let mut logged = String::new();
        while !logged.ends_with(&format!("{END}\n")) {
            if std::io::BufRead::read_line(&mut log, &mut logged).unwrap() == 0 {
                break;
            }
        }
        // `wait_with_output` closes the child's standard input first.
        let shown = shown.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&shown.stdout);
        assert!(shown.status.success(), "{stdout}\n{logged}");
        assert!(
            logged.contains("daemon: named file records: 1 writes failed\n"),
            "{logged}"
        );

        let (reader, refusing) = std::io::pipe().unwrap();
        drop(reader);
        let output = child("its reports are refused")
            .stderr(refusing)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{stdout}");
        assert!(
            stdout.contains("1 passed"),
            "the child must run exactly this test:\n{stdout}"
        );
        return;
    }
    let shown = std::env::var_os(CHILD).is_some_and(|role| role == READ);
    if shown {
        // The child's own bound: its parent reads until the last report below or the child's end.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(20));
            std::process::exit(1);
        });
    }
    let (full, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let taken = (0..8).map(|index| format!("nfd_{index}"));
    for older in std::iter::once("domain:named-files".to_owned()).chain(taken) {
        store_statement(&full, &project, (&older, "s0", "An older row."), false);
    }
    let binding = session_binding(&project, "s1");
    let said = format!("Read {NOTES} first.");
    let mut messages = vec![ck("s1-u1", 1, &said)];
    messages.extend(read("a1", 2, NOTES));
    let observed = full
        .observe_named_files(&binding, &window("s1", &messages))
        .expect("the window shows a use");
    let record = full
        .named_files
        .keep(
            &binding.kernel_project,
            &binding.session,
            &observed,
            now_ms(),
        )
        .expect("the file exists");
    assert_eq!(write(&full, record), 0);
    assert!(full.capture_commit_gate.lock().is_ok());
    if shown {
        // The writer's queue keeps order, so the report of the failure stands ahead of this one. The process
        // stays until the parent has read it: an exit drops what is still queued.
        reportln!("{END}");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}

/// Over the routes: a Pi result whose row states no outcome shows no use. A result without
/// `isError`, with the string `"false"`, with `true`, and with `false` beside a `content` that
/// is no array each record nothing, and the result with the boolean `false` and a content
/// array records its file.
#[tokio::test]
async fn a_pi_result_shows_a_use_when_its_row_states_success() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    let unknown: [fn(&mut Value); 4] = [
        |result| {
            result.as_object_mut().unwrap().remove("isError");
        },
        |result| result["isError"] = json!("false"),
        |result| result["isError"] = json!(true),
        |result| result["content"] = json!("the text of the file"),
    ];
    for (index, change) in unknown.into_iter().enumerate() {
        let mut rows = pi_turn(true);
        rows.truncate(3);
        change(&mut rows[2]["message"]);
        let served = serve_pi(&handler, WRITER, "writer", &rows).await.unwrap();
        assert_eq!(served["status"], "ok", "{index}: {served}");
        settle(&handler).await;
        assert!(
            stored_records(&handler, &project).is_empty(),
            "result {index} records nothing"
        );
    }
    let mut rows = pi_turn(true);
    rows.truncate(3);
    let served = serve_pi(&handler, WRITER, "writer", &rows).await.unwrap();
    assert_eq!(served["status"], "ok", "{served}");
    settle(&handler).await;
    assert_eq!(stored_paths(&handler, &project), [NOTES]);
}

/// A message names a file by its absolute path under the project root, and a `read` of that
/// absolute path uses it: the record holds the path relative to the root.
#[tokio::test]
async fn an_absolute_path_under_the_root_is_recorded_relative_to_it() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let absolute = project.join(NOTES);
    let absolute = absolute.to_str().unwrap();
    let said = format!("The release steps are in {absolute}.");
    assert_eq!(
        turn(&handler, &project, "s1", &said, read("a1", 2, absolute)),
        1
    );
    assert_eq!(stored_paths(&handler, &project), [NOTES]);
    assert_eq!(delivered_paths(&handler, &project, "reader"), [NOTES]);
}

/// The `bash` match is one of spelling: a command whose only mention of the named file is in
/// a comment records the file, and the element a later session is delivered says what that
/// establishes, that the agent read the file or named it in a command it ran.
#[tokio::test]
async fn a_file_named_in_a_commands_comment_is_recorded_and_the_note_says_named() {
    let (handler, _dir, project) = project_with(&[("tools/check.sh", "exit 0\n")]).await;
    let said = "Run tools/check.sh before you finish.";
    let ran = shell("a1", 2, "echo done # tools/check.sh runs in CI");
    assert_eq!(turn(&handler, &project, "s1", said, ran), 1);
    let binding = session_binding(&project, "reader");
    let read = canonical_memory::read_project_memory(
        &handler.kernel,
        &binding.kernel_project,
        "reader",
        binding.config.memory_budget_tokens,
    );
    let block = memory_render::render_delivered_memory_block(read.rows());
    assert!(
        block.contains("the agent then read or named in a command it ran, most used first."),
        "{block}"
    );
    assert!(
        block.contains("\ntools/check.sh (the agent used it in 1 earlier session, last on "),
        "{block}"
    );
}

/// The delete of the project's memory overwrites a record of a file, one that is kept for a named person too, and a
/// fresh block does not name it. The commit that wrote a record, repeated behind the delete as a pass that was queued
/// ahead of it repeats it, is a replay and stores nothing.
#[tokio::test]
async fn a_deleted_projects_file_is_overwritten_and_its_repeated_record_stores_nothing() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    handler.bind_route(test_route(WRITER), session_binding(&project, "writer"));
    let store = handler.kernel.kernel_store().unwrap();
    let hers = persons_binding(&project, "pi", Some("alice"), "reader");
    let writers = [None, Some("alice")].map(|who| persons_binding(&project, "pi", who, "s1"));
    for writer in &writers {
        notes_are_read(&handler, writer).await;
    }
    assert_eq!(delivered_paths(&handler, &project, "reader"), [NOTES]);
    assert_eq!(paths_of(&lines_read_by(&handler, &hers)), [NOTES]);
    let request = kernel_route_fixtures::commit_request(
        &project,
        "writer",
        "delete",
        vec![json!({"op": "erase_project", "operator_id": "operator-1"})],
        Vec::new(),
    );
    let answer = handler
        .dispatch_value_for_test(test_route(WRITER), request)
        .await;
    // This handler has no data home, so it cannot tell of a projection.
    assert_eq!(tool_body(answer)["erase"]["cause"], "search_projection");
    let tip = store.tip().unwrap();
    for writer in &writers {
        let deadline = Instant::now() + Duration::from_secs(5);
        named_files::record(&store, &writer.reader(), "s1", NOTES, 1_000, deadline).unwrap();
    }
    assert_eq!(store.tip().unwrap(), tip);
    assert!(delivered_paths(&handler, &project, "reader").is_empty());
    assert!(lines_read_by(&handler, &hers).is_empty());
    let rows = decision_rows(&handler);
    assert_eq!(rows.len(), 2, "{rows:?}");
    for (id, _, payload) in &rows {
        let erased = r#"{"summary":"[redacted:operator]","rationale":""}"#;
        assert!(id.starts_with("nfu_") && payload == erased, "{rows:?}");
    }
    let live = "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NULL";
    let file = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
    assert_eq!(file.query_row(live, [], |row| row.get(0)), Ok(0));
}

/// The decisions of the store's file in the order of their commits: the object id, the scope and the stored payload.
fn decision_rows(handler: &Handler) -> Vec<(String, String, String)> {
    let store = handler.kernel.kernel_store().unwrap();
    rusqlite::Connection::open(store.db_path_for_test())
        .unwrap()
        .prepare(
            "SELECT object_id,scope_id,CAST(decision_payload AS TEXT) FROM decisions
             ORDER BY created_commit_seq",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// The SHA-256 over the reader's key, the session's id and the path, each behind its length in eight bytes, little-endian.
fn framed_digest(reader: &str, session: &str, path: &str) -> String {
    let mut framed = Vec::new();
    for part in [reader, session, path] {
        framed.extend((part.len() as u64).to_le_bytes());
        framed.extend(part.as_bytes());
    }
    sha256_hex(&framed)
}

/// What the newest record's commit wrote beside the object: the decision's id, and the key and the digest of the receipt.
fn newest_write(handler: &Handler) -> [String; 3] {
    rusqlite::Connection::open(handler.kernel.kernel_store().unwrap().db_path_for_test())
        .unwrap()
        .query_row(
            "SELECT decision_id,operation_key,request_digest FROM operation_receipts r
             JOIN decisions d ON d.created_commit_seq=r.commit_seq
             WHERE r.producer='named_file_use' ORDER BY r.commit_seq DESC LIMIT 1",
            [],
            |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]),
        )
        .unwrap()
}

/// The time of the passes of [`notes_are_read`].
const USED_MS: i64 = 1_700_000_000_123;

/// Shows the daemon a pass of the binding's session that used [`NOTES`], and waits for the write that the pass starts.
async fn notes_are_read(handler: &Handler, binding: &SessionBinding) {
    let observed = observed_on(handler, binding);
    handler.keep_named_files(binding, &observed, USED_MS);
    settle(handler).await;
}

/// A file that a message of a named person's session named is listed in her next session, in either harness, and in no
/// session of another person or of nobody. Its record stands in her scope and names her as its author and as whom it
/// applies to, and its id derives from her too. Rejects a record in the project's scope, one in hers that names no
/// author, and an id that leaves the session out.
#[tokio::test]
async fn a_file_that_a_named_person_named_is_listed_in_her_sessions_alone() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let hers = persons_binding(&project, "pi", Some("alice"), "s1");
    notes_are_read(&handler, &hers).await;
    assert!(lines_read_by(&handler, &hers).is_empty());
    for (harness, person, listed) in [
        ("opencode", Some("bob"), &[][..]),
        ("pi", Some("bob"), &[]),
        ("pi", None, &[]),
        ("opencode", Some("alice"), &[NOTES]),
        ("pi", Some("alice"), &[NOTES]),
    ] {
        let reader = persons_binding(&project, harness, person, "s2");
        let paths = paths_of(&lines_read_by(&handler, &reader));
        assert_eq!(paths, listed, "{person:?} in {harness}");
    }

    let rows = decision_rows(&handler);
    let [(id, scope, payload)] = &rows[..] else {
        panic!("one record: {rows:?}");
    };
    let reader = format!("{}:{ALICES_TERM}", capture_key(&project));
    let framed = framed_digest(&reader, "s1", NOTES);
    assert_eq!(*id, format!("nfu_{}", &framed[..32]));
    assert_eq!(*scope, format!("project:{reader}"));
    let key = format!("{reader}:named_file_use:{id}");
    assert_eq!(
        newest_write(&handler),
        [format!("dnf_{}", &framed[..32]), key, framed]
    );
    let mut payload: Value = serde_json::from_str(payload).unwrap();
    let rationale = payload.as_object_mut().unwrap().remove("rationale");
    let rationale: Value = serde_json::from_str(rationale.unwrap().as_str().unwrap()).unwrap();
    assert_eq!(
        rationale,
        json!({ "source": "named_file_use", "session": "s1", "used_ms": USED_MS })
    );
    assert_eq!(
        payload,
        json!({ "summary": NOTES, "author": "alice", "applies_to": "alice" })
    );
}

/// A session that names nobody records a file for every reader, under the id and the receipt that it had before a
/// record could be one person's. Each reader counts the sessions whose records it reads: the use in a named person's
/// session adds to the count of her own next session alone. Rejects a list that holds a person's own records alone.
#[tokio::test]
async fn a_session_with_no_name_records_a_file_for_every_reader_under_the_same_id() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    for (person, session) in [(Some("alice"), "s1"), (None, "s2")] {
        notes_are_read(&handler, &persons_binding(&project, "pi", person, session)).await;
    }
    let digest = capture_key(&project);
    let rows = decision_rows(&handler);
    let (id, scope, payload) = &rows[1];
    let framed = framed_digest(&digest, "s2", NOTES);
    assert_eq!(*id, format!("nfu_{}", &framed[..32]));
    assert_eq!(*scope, format!("project:{digest}"));
    let key = format!("{digest}:named_file_use:{id}");
    assert_eq!(
        newest_write(&handler),
        [format!("dnf_{}", &framed[..32]), key, framed]
    );
    let payload: Value = serde_json::from_str(payload).unwrap();
    let members: Vec<&String> = payload.as_object().unwrap().keys().collect();
    assert_eq!(members, ["rationale", "summary"]);

    for (person, sessions) in [
        (None, "1 earlier session,"),
        (Some("bob"), "1 earlier session,"),
        (Some("alice"), "2 earlier sessions,"),
    ] {
        let lines = lines_read_by(&handler, &persons_binding(&project, "pi", person, "s3"));
        assert_eq!(lines.len(), 1, "{person:?}: {lines:?}");
        let used = format!("{NOTES} (the agent used it in {sessions}");
        assert!(lines[0].starts_with(&used), "{person:?}: {lines:?}");
    }
}

/// A named person's list holds her own records and the project's together, and none of another person's; a session that
/// names nobody lists the project's. Rejects the build whose list holds her own alone, and one that lists every record.
#[tokio::test]
async fn a_persons_list_holds_her_own_files_and_the_projects_and_never_anothers() {
    let notes = [
        (Some("alice"), "docs/alice.md"),
        (Some("bob"), "docs/bob.md"),
        (None, "docs/nobody.md"),
    ];
    let (handler, _dir, project) = project_with(&notes.map(|(_, path)| (path, BODY))).await;
    let store = handler.kernel.kernel_store().unwrap();
    for (at, (person, path)) in notes.into_iter().enumerate() {
        let session = format!("s{at}");
        let writer = persons_binding(&project, "pi", person, &session).reader();
        let by = Instant::now() + Duration::from_secs(5);
        named_files::record(&store, &writer, &session, path, USED_MS, by).unwrap();
    }
    for harness in ["pi", "opencode"] {
        for (person, listed) in [
            (Some("alice"), &["docs/alice.md", "docs/nobody.md"][..]),
            (Some("bob"), &["docs/bob.md", "docs/nobody.md"]),
            (None, &["docs/nobody.md"]),
        ] {
            let reader = persons_binding(&project, harness, person, "next");
            let paths = paths_of(&lines_read_by(&handler, &reader));
            assert_eq!(paths, listed, "{person:?} in {harness}");
        }
    }
}

/// A named person's read holds her own records and the project's under its caps. A newer record of another person takes no
/// place of them, by rows or by bytes, and cuts nothing short. Rejects a read that leaves another person's rows out behind
/// its caps.
#[tokio::test]
async fn another_persons_record_takes_no_place_in_a_named_persons_read() {
    let files = ["docs/alice.md", "docs/bob.md"];
    let (handler, _dir, project) = project_with(&files.map(|path| (path, BODY))).await;
    let store = handler.kernel.kernel_store().unwrap();
    let sessions = handler.store().unwrap();
    let [hers, his] =
        ["alice", "bob"].map(|who| persons_binding(&project, "pi", Some(who), "s1").reader());
    let listed_with = |sessions| {
        let wait = named_files::changes::PassWait::default();
        let tip = store.tip().unwrap();
        let (lines, _, cut_short) =
            named_files::delivered(&store, sessions, &hers, "next", tip, &wait).unwrap();
        let lines: Vec<String> = lines.into_iter().map(|line| line.content).collect();
        (paths_of(&lines), cut_short)
    };
    let listed = || listed_with(Some(&*sessions));
    let by = || Instant::now() + Duration::from_secs(5);
    let cap =
        |caps| canonical_memory::cap_for_test(canonical_memory::Capped::NamedFiles, &hers, caps);
    named_files::record(&store, &hers, "s1", files[0], USED_MS, by()).unwrap();
    let her_bytes = decision_rows(&handler)[0].2.len();
    cap((1, 1 << 20));
    assert_eq!(listed(), (vec![files[0].to_owned()], false));
    named_files::record(&store, &his, "s2", files[1], USED_MS + 1, by()).unwrap();
    // One row, and then room for eight rows and for the bytes of her record alone.
    for caps in [(1, 1 << 20), (8, her_bytes)] {
        cap(caps);
        for sessions in [Some(&*sessions), None] {
            let hers = (vec![files[0].to_owned()], false);
            assert_eq!(listed_with(sessions), hers, "{caps:?}");
        }
    }
    // One of the project is a record that she reads, and takes a place by its time.
    let projects = session_binding(&project, "s3").kernel_project;
    named_files::record(&store, &projects, "s3", files[1], USED_MS + 2, by()).unwrap();
    cap((1, 1 << 20));
    assert_eq!(listed(), (vec![files[1].to_owned()], true));
}

/// Two people, and nobody, use one file under one session id: each has a record, and its commit, repeated as a restarted
/// daemon repeats it, replays the first and stores nothing. Rejects an id without the person, whose second write is
/// refused, and a memo that takes the file for recorded once anyone has used it.
#[tokio::test]
async fn two_people_under_one_session_id_each_have_a_record_of_a_file() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let routes =
        [None, Some("alice"), Some("bob")].map(|who| persons_binding(&project, "pi", who, "s1"));
    for route in &routes {
        notes_are_read(&handler, route).await;
    }
    let authors: Vec<Value> = decision_rows(&handler)
        .iter()
        .map(|(_, _, payload)| serde_json::from_str::<Value>(payload).unwrap()["author"].clone())
        .collect();
    assert_eq!(authors, [Value::Null, json!("alice"), json!("bob")]);

    let store = handler.kernel.kernel_store().unwrap();
    let tip = store.tip().unwrap();
    for route in &routes {
        let deadline = Instant::now() + Duration::from_secs(5);
        named_files::record(&store, &route.reader(), "s1", NOTES, 2_000, deadline).unwrap();
    }
    assert_eq!(store.tip().unwrap(), tip);
}

/// The turn of [`pi_turn`] about the file `path`, under ids that begin with `turn`.
fn turn_about(turn: &str, path: &str) -> Vec<Value> {
    let renamed = |row: Value| {
        let row = row.to_string().replace(NOTES, path);
        let row = row.replace("call-1", &format!("{turn}-call"));
        let mut row: Value = serde_json::from_str(&row).unwrap();
        row["id"] = json!(format!("{turn}-{}", row["id"].as_str().unwrap()));
        row
    };
    pi_turn(true).into_iter().map(renamed).collect()
}

fn turn_of(turn: &str) -> Vec<Value> {
    turn_about(turn, NOTES)
}

/// A handler behind a restart, over the stores of `handler`.
async fn restarted_over(handler: Handler, dir: &tempfile::TempDir) -> Handler {
    drop(handler);
    let handler = fold_authority_handler_tests::restarted(dir).await.0;
    let (root, policy) = (dir.path().join("kernel"), StoreOpenPolicy::default());
    handler.kernel.set_expected(true);
    (handler.kernel.open(root, policy, handler.cancel.clone())).await;
    handler
}

/// Serves `rows` as a pass of `session` on `channel`, and counts the notes behind it: alice's, and all others.
async fn notes_behind(
    handler: &Handler,
    channel: u16,
    session: &str,
    rows: &[Value],
) -> (usize, usize) {
    let served = serve_pi(handler, channel, session, rows).await.unwrap();
    assert_eq!(served["status"], "ok", "{served}");
    settle(handler).await;
    let rows = decision_rows(handler);
    let of_hers = rows.iter().filter(|row| row.1.ends_with(ALICES_TERM));
    let hers = of_hers.count();
    (hers, rows.len() - hers)
}

/// A message belongs to the reader on whose route the daemon met it first. In one session id that alice's routes and those
/// that name nobody use by turns, a message that her route has shown first is no use on the other, and one that the other
/// has shown first is, also while her route is open. A message of nobody's that her route then shows too is recorded for her
/// once more. Once her mark stands on the session, the other route records nothing there, no new message either: her name was
/// taken out of it. Behind a restart the last message is hers by that mark, whichever route asks first. Rejects a recorder that takes
/// each message of the window for the reader's own, one that records nothing for a reader once another has opened the id,
/// one that goes by the first look alone once a name is taken out, and one that asks the marks alone.
#[tokio::test]
async fn a_message_is_the_readers_on_whose_route_it_was_first_met() {
    let (handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
    let bind = |handler: &Handler, channel, person, session| {
        let binding = persons_binding(&project, "pi", person, session);
        handler.bind_route(test_route(channel), binding);
    };
    let sends = notes_behind;
    bind(&handler, WRITER, Some("alice"), "s1");
    bind(&handler, READER, None, "s1");
    let hers = turn_of("hers");
    assert_eq!(sends(&handler, WRITER, "s1", &hers[..1]).await, (0, 0));
    assert_eq!(sends(&handler, READER, "s1", &hers).await, (0, 0));
    assert_eq!(sends(&handler, WRITER, "s1", &hers).await, (1, 0));
    assert_eq!(sends(&handler, READER, "s1", &hers).await, (1, 0));
    let nobodys = [hers.clone(), turn_of("nobodys")].concat();
    assert_eq!(sends(&handler, READER, "s1", &nobodys).await, (1, 0));
    assert!(delivered_lines(&handler, &project, "s2").is_empty());

    bind(&handler, WRITER, Some("alice"), "s3");
    bind(&handler, READER, None, "s3");
    let nobodys = turn_of("first");
    assert_eq!(sends(&handler, READER, "s3", &nobodys).await, (1, 1));
    assert!(delivered_lines(&handler, &project, "s3").is_empty());
    assert_eq!(delivered_paths(&handler, &project, "s2"), [NOTES]);
    assert_eq!(sends(&handler, WRITER, "s3", &nobodys).await, (2, 1));

    let (older, last) = (turn_of("older"), turn_of("last"));
    let behind_the_older = |turns: &[&[Value]]| [&older[..1], &turns.concat()].concat();
    for (session, channels) in [
        ("s4", [WRITER, READER]),
        ("s5", [READER, WRITER]),
        ("s6", [WRITER, WRITER]),
    ] {
        bind(&handler, WRITER, Some("alice"), session);
        bind(&handler, READER, None, session);
        for channel in channels {
            let met = sends(&handler, channel, session, &behind_the_older(&[&last[..1]])).await;
            assert_eq!(met, (2, 1), "{session}");
        }
    }
    let handler = restarted_over(handler, &dir).await;
    for session in ["s4", "s5"] {
        bind(&handler, READER, None, session);
        for next in [&[][..], &turn_of("next")] {
            let shown = behind_the_older(&[&last, next]);
            let shown = sends(&handler, READER, session, &shown).await;
            assert_eq!(shown, (2, 1), "{session}");
        }
    }
    // That another route has asked first tells nothing: the session's mark says that the message is hers.
    bind(&handler, WRITER, Some("alice"), "s4");
    let hers = sends(&handler, WRITER, "s4", &behind_the_older(&[&last])).await;
    assert_eq!(hers, (3, 1));
    let moved = dir.path().join("moved");
    std::fs::create_dir_all(moved.join("docs")).unwrap();
    std::fs::write(moved.join(NOTES), BODY).unwrap();
    let elsewhere = persons_binding(&moved, "pi", None, "s6");
    handler.bind_route(test_route(READER), elsewhere);
    // The second pass goes back to an older message: that the folder is proven by then tells nothing of its first reader.
    for shown in [behind_the_older(&[&last]), older.clone()] {
        assert_eq!(sends(&handler, READER, "s6", &shown).await, (3, 1));
    }
}

/// A pass that shows `rows` and fails as it commits: it leaves nothing in the store, no mark of its route either.
async fn fails_with(
    handler: &Handler,
    dir: &tempfile::TempDir,
    session: &str,
    rows: &[Value],
    members: Value,
) {
    let beside = hold_store_writer(dir.path());
    let fails = "ROLLBACK; CREATE TRIGGER fails BEFORE INSERT ON cache_state
        BEGIN SELECT RAISE(ABORT, 'the pass fails'); END";
    beside.execute_batch(fails).unwrap();
    let failed = serve_pi_with(handler, WRITER, session, rows, members).await;
    assert!(failed.is_err(), "{failed:?}");
    beside.execute_batch("DROP TRIGGER fails").unwrap();
}

/// An edit keeps the message's id. Alice's edit of a message of nobody's names another file: it is hers, and the route that
/// names nobody records none for it, also where a message that stood behind it then is shown no more, and where the store
/// has no mark of her since her pass with it failed. The words from before
/// the edit stay nobody's. And a message that her route has shown stays hers behind the delete of her session. Rejects a
/// first reader that goes by the message's id alone, one that is asked for a window's last message alone, and one that is
/// forgotten with the session.
#[tokio::test]
async fn an_edit_is_its_first_readers_and_a_deleted_message_stays_hers() {
    let plan = "docs/plan.md";
    let (handler, dir, project) = project_with(&[(NOTES, BODY), (plan, BODY)]).await;
    let bind = |session| {
        for (channel, person) in [(WRITER, Some("alice")), (READER, None)] {
            let binding = persons_binding(&project, "pi", person, session);
            handler.bind_route(test_route(channel), binding);
        }
    };
    let sends = async |channel, session, rows: &[&[Value]]| {
        notes_behind(&handler, channel, session, &rows.concat()).await
    };
    bind("s1");
    let (first, edited, behind) = (turn_of("a"), turn_about("a", plan), turn_of("b"));
    assert_eq!(
        sends(READER, "s1", &[&first[..1], &behind[..1]]).await,
        (0, 0)
    );
    let shown = [&edited[..1], &behind[..1]].concat();
    fails_with(&handler, &dir, "s1", &shown, json!({})).await;
    assert_eq!(sends(READER, "s1", &[&edited]).await, (0, 0));
    assert_eq!(sends(READER, "s1", &[&first]).await, (0, 1));
    assert_eq!(sends(WRITER, "s1", &[&edited]).await, (1, 1));

    bind("s2");
    let turn = turn_of("c");
    assert_eq!(sends(WRITER, "s2", &[&turn[..1]]).await, (1, 1));
    let delete = json!({ "method": "session.delete", "session_id": "s2" });
    let deleted = handler.dispatch_value_for_test(test_route(WRITER), delete);
    assert_eq!(tool_body(deleted.await)["ok"], true);
    assert_eq!(sends(READER, "s2", &[&turn]).await, (1, 1));
}

/// A message that a pass of alice's has shown first is hers though nothing else says so: the pass fails, so the session has
/// no mark of hers, and her route closes. That holds also where her route records no file, with her capture off or with the
/// session below the project root, and where the failed pass shows a second message behind it. The route that names nobody
/// records no file of it, and her own next route does. Rejects a recorder that goes by marks and open routes alone, one that
/// learns of a first reader only where it records for that reader, and one that learns of a pass's last message alone.
#[tokio::test]
async fn a_message_is_its_first_readers_also_where_her_pass_fails_and_records_none() {
    for (capture, directory) in [(true, ""), (false, ""), (true, "docs")] {
        let (handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
        let bind = |channel, person, capture| {
            let mut binding = persons_binding(&project, "pi", person, "s1");
            binding.config.memory_auto_capture = capture;
            handler.bind_route(test_route(channel), binding);
        };
        bind(WRITER, Some("alice"), capture);
        let members = json!({ "working_directory": directory });
        let shown = pi_turn(true);
        let both = [&shown[..], &turn_of("next")[..1]].concat();
        fails_with(&handler, &dir, "s1", &both, members).await;
        handler.unbind_route(test_route(WRITER));
        let case = format!("{capture}, {directory:?}");
        bind(READER, None, true);
        for window in [&shown, &[&shown[..], &turn_of("next")].concat()] {
            assert_eq!(
                notes_behind(&handler, READER, "s1", window).await,
                (0, 0),
                "{case}"
            );
        }
        bind(WRITER, Some("alice"), true);
        assert_eq!(
            notes_behind(&handler, WRITER, "s1", &shown).await,
            (1, 0),
            "{case}"
        );
    }
}

/// A person's route goes on recording the files of her own messages while another person's route of the session id is open,
/// and behind a mark of his on the session. His route, which the two marks let in, or which has a session of its own
/// without his, records those of his own messages, and neither route one that the other has shown first, he none behind a
/// restart either. An answer of his agent is queued under his name, and behind a pass of hers that shows it under hers no
/// more. Rejects the build that records nothing for either then, one that records for whoever shows a message, one that
/// looks for a message in his own session alone, and one that queues one answer for both.
#[tokio::test]
async fn two_persons_of_one_session_id_each_record_the_files_of_their_own_messages() {
    for is_marked in [true, false] {
        two_persons_record_their_own(is_marked).await;
    }
}

async fn two_persons_record_their_own(is_marked: bool) {
    let names = ["first", "beside", "marked", "his", "last"];
    let paths = names.map(|name| format!("docs/{name}.md"));
    let files = paths.each_ref().map(String::as_str);
    let (handler, dir, project) = project_with(&files.map(|path| (path, BODY))).await;
    for (channel, person) in [(WRITER, "alice"), (READER, "bob")] {
        let binding = persons_binding(&project, "pi", Some(person), "ses");
        handler.bind_route(test_route(channel), binding);
    }
    let mut shown = Vec::new();
    for (turn, path) in [("a", files[0]), ("b", files[1]), ("c", files[2])] {
        if turn == "c" && is_marked {
            store_mark(&handler.store().unwrap(), &project, BOBS_TERM);
        }
        shown.extend(turn_about(turn, path));
        let served = serve_pi(&handler, WRITER, "ses", &shown).await;
        assert_eq!(served.unwrap()["status"], "ok", "{turn}");
        settle(&handler).await;
    }
    for (turn, path, first, other, notes) in [
        ("d", files[3], READER, WRITER, [(3, 0), (3, 0), (3, 1)]),
        ("e", files[4], WRITER, READER, [(3, 1), (3, 1), (4, 1)]),
    ] {
        let asked = shown.len() + 1;
        shown.extend(turn_about(turn, path));
        let passes = [(first, asked), (other, shown.len()), (first, shown.len())];
        for ((channel, rows), notes) in passes.into_iter().zip(notes) {
            let behind = notes_behind(&handler, channel, "ses", &shown[..rows]).await;
            assert_eq!(behind, notes, "{turn} on {channel}");
        }
    }
    let his = handler.facade_binding(test_route(READER)).unwrap();
    assert_eq!(his.session == "ses", is_marked);
    let of = |row: &(String, String, String)| {
        let payload: Value = serde_json::from_str(&row.2).unwrap();
        (payload["author"].clone(), payload["summary"].clone())
    };
    let notes: Vec<_> = decision_rows(&handler).iter().map(of).collect();
    let authors = ["alice", "alice", "alice", "bob", "alice"];
    let expected = std::iter::zip(authors, files).map(|(who, path)| (json!(who), json!(path)));
    assert_eq!(notes, Vec::from_iter(expected));

    let answer = json!({ "id": "said", "message": {
        "role": "assistant",
        "content": [{ "type": "text", "text": "The release steps are followed." }],
        "usage": {}, "stopReason": "stop", "timestamp": 9
    } });
    shown.push(answer);
    for channel in [READER, WRITER] {
        notes_behind(&handler, channel, "ses", &shown).await;
    }
    let queued = handler.store().unwrap().with_fenced_conn_for_test(|conn| {
        let key = "SELECT group_concat(DISTINCT project) FROM memory_capture_jobs WHERE text<>''";
        conn.query_row(key, [], |row| row.get::<_, String>(0))
    });
    let queued = queued.unwrap();
    let holds = [ALICES_TERM, BOBS_TERM].map(|term| queued.contains(term));
    assert_eq!(holds, [false, true], "{queued}");

    let asked = shown.len() + 1;
    shown.extend(turn_about("f", files[0]));
    notes_behind(&handler, WRITER, "ses", &shown[..asked]).await;
    let handler = restarted_over(handler, &dir).await;
    handler.bind_route(
        test_route(READER),
        persons_binding(&project, "pi", Some("bob"), "ses"),
    );
    assert_eq!(notes_behind(&handler, READER, "ses", &shown).await, (4, 1));
}

/// Behind a restart the marks of the session that holds a message tell whose it is: bob's, where his alone stands there, and
/// of no reader where another person's stands beside it or cannot be read, or where another person's capture queue holds the
/// message. Alice's open route tells nothing. A message that
/// his route has shown since the start is his whatever stands there. Rejects a look at the first mark alone, a failed read
/// that is taken for no mark, and a recorder that gives way to another person's open route.
#[tokio::test]
async fn the_marks_beside_a_stored_message_tell_whose_it_is_behind_a_restart() {
    for (stored, is_known, is_his) in [
        ("hers", false, false),
        ("unread", false, false),
        ("queued", false, false),
        ("none", false, true),
        ("hers", true, true),
        ("unread", true, true),
    ] {
        let (mut handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
        let his = persons_binding(&project, "pi", Some("bob"), "ses");
        handler.bind_route(test_route(WRITER), his.clone());
        let mut shown = pi_turn(false);
        shown[0]["id"] = json!("ses-u1");
        let opened = serve_pi(&handler, WRITER, "ses", &shown).await;
        assert_eq!(opened.unwrap()["status"], "ok");
        if !is_known {
            handler = restarted_over(handler, &dir).await;
        }
        let hers = persons_binding(&project, "pi", Some("alice"), "ses");
        handler.bind_route(test_route(READER), hers);
        let text = shown[0]["message"]["content"].as_str().unwrap();
        let mut messages = vec![ck("ses-u1", 1, text)];
        if is_known {
            let asked = handler.observe_named_files(&his, &window("ses", &messages));
            assert!(asked.is_none());
        }
        messages.extend(read("a1", 2, NOTES));
        // On one root his mark is read ahead of hers: the term of his name is the lesser. A value that is no text
        // fails the read of the rows.
        let hers = root_values(&project, &[ALICES_TERM]).pop().unwrap();
        let value = match stored {
            "hers" => Some(hers.into_bytes()),
            "unread" => Some([hers.as_bytes(), &[0xff]].concat()),
            "queued" => Some(format!("{}:{ALICES_TERM}", capture_key(&project)).into_bytes()),
            _ => None,
        };
        if let Some(value) = value {
            let insert = match stored {
                "queued" => "INSERT INTO memory_capture_jobs(job_id, project, harness, session_id, message_id, role, text, created_at_ms)
                             VALUES ('job', CAST(?1 AS TEXT), 'pi', 'ses', 'ses-u1', 'user', '', 1)",
                _ => "INSERT INTO transform_session_roots(session_id, project_root, observed_at)
                      VALUES ('ses', CAST(?1 AS TEXT), 0)",
            };
            let store = handler.store().unwrap();
            let stored = store.with_fenced_conn_for_test(|conn| conn.execute(insert, [value]));
            assert_eq!(stored.unwrap(), 1);
        }
        let observed = handler.observe_named_files(&his, &window("ses", &messages));
        assert_eq!(observed.is_some(), is_his, "{stored}, known {is_known}");
    }
}

/// Behind a restart a message that bob's own session of the id holds is his, also where it is shown next on the route of
/// alice, whose session is the first of the id. Rejects a question that asks the first session of an id alone.
#[tokio::test]
async fn a_message_of_a_persons_own_session_is_theirs_behind_a_restart() {
    let (handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
    let bind = |handler: &Handler| {
        for (channel, person) in [(WRITER, "alice"), (READER, "bob")] {
            let binding = persons_binding(&project, "pi", Some(person), "s1");
            handler.bind_route(test_route(channel), binding);
        }
    };
    bind(&handler);
    let (hers, his) = (turn_about("hers", "docs/gone.md"), turn_of("his"));
    for (channel, rows) in [(WRITER, &hers[..]), (READER, &his[..1])] {
        assert_eq!(notes_behind(&handler, channel, "s1", rows).await, (0, 0));
    }
    let handler = restarted_over(handler, &dir).await;
    bind(&handler);
    let both = [hers, his.clone()].concat();
    assert_eq!(notes_behind(&handler, WRITER, "s1", &both).await, (0, 0));
    assert_eq!(notes_behind(&handler, READER, "s1", &his).await, (0, 1));
}

/// A route that names nobody notes no file where the store cannot say whether a named person's route has served the session,
/// also of a message that nobody has shown first. Rejects a read that fails taken for no mark.
#[tokio::test]
async fn a_route_of_nobody_notes_nothing_where_the_marks_cannot_be_read() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let nobodys = session_binding(&project, "ses");
    let mut messages = vec![ck("ses-u1", 1, &format!("Read {NOTES} first."))];
    messages.extend(read("a1", 2, NOTES));
    let shown = window("ses", &messages);
    let notes = || (handler.observe_named_files(&nobodys, &shown)).is_some();
    assert!(notes());
    let set_aside = "ALTER TABLE transform_session_roots RENAME TO set_aside";
    let store = handler.store().unwrap();
    store.execute_tag_sql_for_test(set_aside).unwrap();
    assert!(!notes());
}

/// A session that one named person alone used, or nobody ever named, records a turn for its reader however the session
/// is opened again in the middle of it: by `/reload`, by `/resume` or a new start of Pi, in a second process, as a fork
/// under a new id, and behind a restart of the daemon.
#[tokio::test]
async fn a_session_of_one_reader_records_a_turn_over_each_way_to_open_it_again() {
    for person in [None, Some("alice")] {
        for again in ["reload", "resume", "beside", "fork", "restart"] {
            let (mut handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
            let bind = |handler: &Handler, channel, session| {
                let binding = persons_binding(&project, "pi", person, session);
                handler.bind_route(test_route(channel), binding);
            };
            bind(&handler, WRITER, "s1");
            let opened = serve_pi(&handler, WRITER, "s1", &pi_turn(false)).await;
            assert_eq!(opened.unwrap()["status"], "ok", "{person:?}, {again}");
            if ["resume", "fork"].contains(&again) {
                handler.unbind_route(test_route(WRITER));
            }
            if again == "restart" {
                handler = restarted_over(handler, &dir).await;
            }
            let channel = if again == "reload" { WRITER } else { READER };
            let session = if again == "fork" { "s2" } else { "s1" };
            bind(&handler, channel, session);
            let served = serve_pi(&handler, channel, session, &pi_turn(true)).await;
            assert_eq!(served.unwrap()["status"], "ok", "{person:?}, {again}");
            settle(&handler).await;
            let rows = decision_rows(&handler);
            assert_eq!(rows.len(), 1, "{person:?}, {again}: {rows:?}");
            let hers = rows[0].1.ends_with(ALICES_TERM);
            assert_eq!(hers, person.is_some(), "{again}");
        }
    }
}

/// A named person who took the 64 places of a session leaves the places of a session of that id with no name: her pass
/// stores nothing, and the same pass on the other route stores the project's record. Rejects places counted by the
/// session's id.
#[tokio::test]
async fn a_person_with_no_place_left_takes_none_of_a_session_with_no_name() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let hers = persons_binding(&project, "pi", Some("alice"), "s1");
    handler
        .named_files
        .fill_session_for_test(&hers.reader(), "s1");
    let nobodys = session_binding(&project, "s1");
    let observed = observed_on(&handler, &nobodys);
    notes_are_read(&handler, &hers).await;
    assert_eq!(decision_rows(&handler), []);
    handler.keep_named_files(&nobodys, &observed, USED_MS);
    settle(&handler).await;
    let rows = decision_rows(&handler);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].1, format!("project:{}", capture_key(&project)));
}

/// A route whose principal's name the redaction would rewrite shows a use and stores no record, for that principal or
/// for the project. Rejects a recorder that falls back to the project's scope.
#[tokio::test]
async fn a_name_that_the_redaction_would_rewrite_records_no_file_for_anyone() {
    let (handler, _dir, project) = project_with(&[(NOTES, BODY)]).await;
    let name = ["alice GPG_PASSPHRASE=lantern", "!kq7-9"].concat();
    let flagged = persons_binding(&project, "pi", Some(&name), "s1");
    notes_are_read(&handler, &flagged).await;
    assert_eq!(decision_rows(&handler), []);
}

/// A record that an earlier build wrote for a named person's session is the project's. It stays as it is when that
/// session uses the file again: the use has a record of her own beside it, and her block counts the two as one session.
/// Once the store holds the session as hers, by her mark or by what it captured of it under her name, the list of another
/// person leaves the earlier record out, and so it does where the store does not say. What the store holds of a
/// session of that id in another project changes no list here. Rejects the id of the earlier record
/// for the new one, which the store then refuses, and a list that gives a person the files of another person's earlier
/// sessions.
#[tokio::test]
async fn a_record_from_before_stays_the_projects_beside_a_named_persons_own() {
    for known_by in ["mark", "capture"] {
        let (handler, dir, project) = project_with(&[(NOTES, BODY)]).await;
        // The earlier record has the later use, so the day of a line says which records it counts.
        let earlier = session_binding(&project, "s1").kernel_project;
        let store = handler.kernel.kernel_store().unwrap();
        let by = Instant::now() + Duration::from_secs(5);
        named_files::record(&store, &earlier, "s1", NOTES, USED_MS + 2 * 86_400_000, by).unwrap();
        let before = decision_rows(&handler);
        let hers = persons_binding(&project, "pi", Some("alice"), "s1");
        notes_are_read(&handler, &hers).await;
        let rows = decision_rows(&handler);
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_eq!(rows[..1], before);
        assert!(rows[1].1.ends_with(ALICES_TERM), "{rows:?}");
        let listed = |person: Option<&str>| {
            let lines = lines_read_by(&handler, &persons_binding(&project, "pi", person, "s2"));
            let used = "in 1 earlier session, last on 2023-11-16;";
            assert!(
                lines.iter().all(|line| line.contains(used)),
                "{person:?}: {lines:?}"
            );
            lines.len()
        };
        let readers = [None, Some("bob"), Some("alice")];
        assert_eq!(readers.map(listed), [1, 1, 1], "{known_by}");
        let other_project = dir.path().join("other-project");
        std::fs::create_dir(&other_project).unwrap();
        for (root, his) in [(&other_project, 1), (&project, 0)] {
            let sessions = handler.store().unwrap();
            let (insert, value) = match known_by {
                "mark" => (
                    "INSERT INTO transform_session_roots(session_id, project_root, observed_at) VALUES ('s1', ?1, 0)",
                    root_values(root, &[ALICES_TERM]).pop().unwrap(),
                ),
                _ => (
                    "INSERT INTO memory_capture_jobs(job_id, project, harness, session_id, message_id, role, text, created_at_ms)
                     VALUES (?1, ?1, 'pi', 's1', 'm', 'user', '', 1)",
                    persons_binding(root, "pi", Some("alice"), "s1").reader().reader_key(),
                ),
            };
            let stored = sessions.with_fenced_conn_for_test(|conn| conn.execute(insert, [value]));
            assert_eq!(stored.unwrap(), 1);
            assert_eq!(readers.map(listed), [1, his, 1], "{known_by} at {root:?}");
        }
        *handler.store.lock().unwrap() = None;
        assert_eq!(
            [None, Some("bob")].map(listed),
            [1, 0],
            "with no store: {known_by}"
        );
    }
}
