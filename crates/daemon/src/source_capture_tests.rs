//! Source capture through the transform handler against a real memory store and a real kernel store: consent, the background slot, dispositions, response independence, restart replay, shutdown, and disclosure.

use std::num::NonZeroUsize;
use std::sync::mpsc;

use kernel::source_identity::OccurrenceClass;
use kernel::{ArtifactHandle, KernelStore, LiveDescriptor, SourceClass, Surface, TaintClass};

use super::use_outcome_writer_tests::seed_memories;
use super::*;
use crate::harness_sources::MAX_SOURCE_BATCH_UNITS;
use crate::memory_capture::UserConsent;
use crate::project_docs::DocumentPath;
use crate::source_capture::{Count, Settlement};

const SESSION: &str = "ses";
/// A literal that must never reach a log line, a counter, or the health report.
const SENTINEL: &str = "capture-sentinel-7f3a";

fn capture_config(enabled: bool) -> DaemonConfig {
    let mut config = default_test_config();
    config.model_chain.clear();
    config.source_capture_enabled = enabled;
    config
}

async fn capture_handler(
    config: DaemonConfig,
    kernel: bool,
) -> (Handler, tempfile::TempDir, PathBuf) {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, dir, project) = if kernel {
        handler_with_store_and_kernel(producer, config.clone()).await
    } else {
        handler_with_store(producer, config.clone())
    };
    rebind(&handler, &project, config);
    (handler, dir, project)
}

fn rebind(handler: &Handler, project: &Path, config: DaemonConfig) {
    let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
    bound.config = config;
    handler.bind_route(test_route(7), bound);
}

fn opencode_user(id: &str, created: u64, text: &str) -> Value {
    json!({
        "info": { "id": id, "sessionID": SESSION, "role": "user", "time": { "created": created } },
        "parts": [{ "type": "text", "text": text }],
    })
}

/// An assistant turn with text, a `bash` tool that failed, and a `read` tool that completed.
fn opencode_assistant_with_tools(id: &str, completed: u64) -> Value {
    json!({
        "info": { "id": id, "sessionID": SESSION, "role": "assistant",
                  "time": { "created": completed - 10, "completed": completed } },
        "parts": [
            { "type": "text", "text": "Running the checks." },
            { "type": "tool", "callID": "call_bash", "tool": "bash",
              "state": { "status": "error", "error": "exit 2: cargo not found\n",
                         "input": { "command": "cargo test" },
                         "time": { "start": completed - 5, "end": completed - 4 } } },
            { "type": "tool", "callID": "call_read", "tool": "read",
              "state": { "status": "completed", "output": "fn main() {}\n",
                         "input": { "filePath": "src/main.rs" }, "title": "src/main.rs",
                         "metadata": {},
                         "time": { "start": completed - 3, "end": completed - 2 } } },
        ],
    })
}

pub(super) fn transform_with(native: &[Value], base: &str) -> Value {
    let decoded = codec::decode_opencode(native);
    let messages: Vec<IngressMessage> = decoded
        .messages
        .into_iter()
        .map(|mut message| {
            message.ck.meta.created_at_ms = Some(1_000 + message.ordinal as i64);
            message
        })
        .collect();
    let mut request = request_with_usage(messages, 1_000, 200_000);
    request["serializer_profile"] = json!("opencode-aisdk");
    request["native_messages"] = json!(native);
    request["base_revision"] = json!(base);
    request
}

/// Runs one pass as the transport does: the response settles, then its after-response work starts. Returns the response without its timings and its output revisions, which name the daemon incarnation that served them.
pub(super) async fn pass(handler: &Handler, request: Value) -> Value {
    pass_on(handler, test_route(7), request).await
}

pub(super) async fn pass_on(handler: &Handler, route: RouteHandle, request: Value) -> Value {
    let request = handler.test_client_prepare_request(request);
    let mut outcome = handler
        .handle_transform_for_test(route, request.clone())
        .await;
    let after = outcome.take_after_response();
    let applied = handler.test_client_apply(&request, outcome);
    let mut response: Value = match applied {
        PreparedOutcome::Response(bytes) => serde_json::from_slice(&bytes).unwrap(),
        PreparedOutcome::Error { code, message } => panic!("unexpected error {code}: {message}"),
        other => panic!("unexpected outcome {other:?}"),
    };
    if let Some(after) = after {
        after.run();
    }
    let fields = response.as_object_mut().unwrap();
    fields.remove("timings");
    fields.remove("output_revision");
    fields.remove("previous_output_revision");
    response
}

pub(super) async fn settle(handler: &Handler) {
    for _ in 0..1_000 {
        if handler.source_capture.is_idle() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the capture job never finished");
}

pub(super) fn report(handler: &Handler) -> Value {
    handler.source_capture.report(false, now_ms())
}

fn kernel_store(handler: &Handler) -> Arc<KernelStore> {
    handler.kernel.kernel_store().unwrap()
}

/// Opens the Kernel at `root` once the previous owner's lease is released: a dropped handler's background work can still hold it for a moment, as `reopen_store_after_restart` waits out for the memory store.
pub(super) async fn reopen_kernel_after_restart(root: &Path) -> KernelStore {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match KernelStore::open(root) {
            Ok(kernel) => return kernel,
            Err(kernel::KernelError::Held) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(error) => panic!("reopen the kernel after a restart: {error}"),
        }
    }
}

/// The Kernel tip minus the use-outcome serves the handler wrote: each written serve is one commit, and a
/// document pass that folds HARD over a new served set writes one beside whatever capture commits.
fn capture_tip(handler: &Handler) -> i64 {
    let serves = handler
        .use_outcome_writes
        .get(crate::use_outcome_writer::UseOutcomeWrite::Written);
    kernel_store(handler).tip().unwrap() - i64::try_from(serves).unwrap()
}

pub(super) fn live(store: &KernelStore, class: OccurrenceClass) -> Vec<LiveDescriptor> {
    let budget = kernel::applicability::EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(5)),
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let tip = store.tip().unwrap();
    let mut rows = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = store
            .live_source_descriptors(
                class,
                tip,
                after.as_deref(),
                NonZeroUsize::new(64).unwrap(),
                &budget,
            )
            .unwrap();
        rows.extend(page.rows);
        match page.next {
            Some(next) => after = Some(next),
            None => return rows,
        }
    }
}

fn bytes_of(store: &KernelStore, row: &LiveDescriptor) -> String {
    String::from_utf8(
        store
            .read_artifact(&ArtifactHandle {
                digest: row.detail.artifact_digest.clone(),
                evidence_id: row.detail.evidence_id.clone(),
            })
            .unwrap(),
    )
    .unwrap()
}

fn identity_of(row: &LiveDescriptor) -> Vec<(&str, &str)> {
    row.detail
        .identity
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect()
}

/// AC1, AC2 (bytes and outcome), AC3 (with the outcome's tool name): a user text block, a failed `bash` tool, and a completed `read` tool publish with their native identity and exact bytes; the read output admits as an untrusted tool result and stores `Sensitive`; a second pass publishes nothing new, and after the memo is lost the kernel answers from its receipts.
#[tokio::test]
async fn an_opencode_window_publishes_its_native_sources_once_and_replays_after_memo_loss() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let window = [
        opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
        opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
    ];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let digest = kernel_routes::ProjectBinding::new(&project)
        .digest()
        .to_owned();

    let messages = live(&store, OccurrenceClass::Messages);
    let user: Vec<&LiveDescriptor> = messages
        .iter()
        .filter(|row| identity_of(row)[3] == ("message_id", "msg_u1"))
        .collect();
    assert_eq!(user.len(), 1, "one descriptor per user text block");
    assert_eq!(
        identity_of(user[0]),
        vec![
            ("project_id", digest.as_str()),
            ("harness", "opencode"),
            ("session_id", SESSION),
            ("message_id", "msg_u1"),
            ("block_index", "0"),
        ]
    );
    assert_eq!(bytes_of(&store, user[0]), "please run the tests");

    let tools = live(&store, OccurrenceClass::RawToolSpans);
    let error = tools
        .iter()
        .find(|row| row.detail.representation == "tool_error")
        .expect("the failed bash call publishes its error");
    assert_eq!(identity_of(error)[4], ("tool_call_id", "call_bash"));
    assert_eq!(bytes_of(&store, error), "exit 2: cargo not found\n");
    // AC2: the failed call's record says so; the fixture's error part reports no exit code.
    let record = error
        .detail
        .outcome
        .as_ref()
        .expect("a tool descriptor stores its record");
    assert_eq!(
        (record.status, record.tool_name.as_str(), record.exit_code),
        (kernel::ToolStatus::Error, "bash", None)
    );
    let output = tools
        .iter()
        .find(|row| row.detail.representation == "tool_output")
        .expect("the read call publishes its output");
    assert_eq!(identity_of(output)[4], ("tool_call_id", "call_read"));
    // AC3: the read call's record names its tool and its byte length.
    let record = output
        .detail
        .outcome
        .as_ref()
        .expect("a tool descriptor stores its record");
    assert_eq!(
        (record.status, record.tool_name.as_str(), record.byte_length),
        (kernel::ToolStatus::Completed, "read", 13)
    );
    assert_eq!(output.sensitivity, kernel::Sensitivity::Sensitive);
    let admission: (String, String) = rusqlite::Connection::open_with_flags(
        project
            .parent()
            .unwrap()
            .join("kernel")
            .join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .query_row(
        "SELECT source_class,taint_class FROM admission_decisions WHERE subject_object_id=?1",
        [&output.object_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap();
    assert_eq!(
        admission,
        (
            SourceClass::TrustedToolResult.as_str().to_owned(),
            TaintClass::ToolUntrustedOutput.as_str().to_owned()
        )
    );
    let published = report(&handler)["units_published"].as_u64().unwrap();
    assert!(published >= 4, "{}", report(&handler));

    // The same window again: the memo answers and nothing new reaches the kernel.
    let tip = store.tip().unwrap();
    pass(&handler, transform_with(&window, "base-2")).await;
    settle(&handler).await;
    assert_eq!(store.tip().unwrap(), tip);
    assert!(report(&handler)["units_memo_skipped"].as_u64().unwrap() >= published);

    // A restart empties the memo; the kernel replays its receipts and publishes nothing new.
    handler.source_capture.forget_memo_for_test();
    pass(&handler, transform_with(&window, "base-3")).await;
    settle(&handler).await;
    assert_eq!(store.tip().unwrap(), tip);
    assert_eq!(
        report(&handler)["units_replayed"].as_u64().unwrap(),
        published
    );
}

/// AC9, gate half: with the key off, `memory_enabled` off, or a subagent session, no handoff is offered and nothing reaches the kernel.
#[tokio::test]
async fn capture_off_memory_off_or_a_subagent_session_runs_no_adapter() {
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "hello")];
    for (label, config, subagent) in [
        ("key off", capture_config(false), false),
        (
            "memory off",
            DaemonConfig {
                memory_enabled: false,
                ..capture_config(true)
            },
            false,
        ),
        ("subagent", capture_config(true), true),
    ] {
        let (handler, _dir, _project) = capture_handler(config, true).await;
        let mut request = transform_with(&window, "base-1");
        request["is_subagent"] = json!(subagent);
        let tip = kernel_store(&handler).tip().unwrap();
        pass(&handler, request).await;
        settle(&handler).await;
        let report = report(&handler);
        for (name, value) in report.as_object().unwrap() {
            if name != "oldest_deferred_age_ms" {
                assert_eq!(value, 0, "{label}: {name}");
            }
        }
        assert_eq!(kernel_store(&handler).tip().unwrap(), tip, "{label}");
    }
}

/// A session with other keys than the daemon's leaves no text of its own for a review: neither a message nor what a
/// tool gave back. The same session with the daemon's keys leaves both.
#[tokio::test]
async fn a_session_with_other_keys_publishes_no_source() {
    let mut config = capture_config(true);
    config.model_chain = vec!["anthropic/claude-sonnet-5".to_string()];
    let window = [
        opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
        opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
    ];
    for (differences, publishes) in [
        (
            BTreeMap::from([("anthropic", host_runtime::CredentialDifference::Differs)]),
            false,
        ),
        (BTreeMap::new(), true),
    ] {
        let (handler, _dir, project) = capture_handler(config.clone(), true).await;
        handler.bind_session(
            test_route(7),
            kernel_route_fixtures::route_identity(&project, "opencode", SESSION),
            Some(&keys_found(differences.clone())),
            (
                Arc::new(config.clone()),
                kernel_routes::ProjectBinding::new(&project),
            ),
        );
        pass(&handler, transform_with(&window, "base-1")).await;
        settle(&handler).await;
        for class in [OccurrenceClass::Messages, OccurrenceClass::RawToolSpans] {
            let published = !live(&kernel_store(&handler), class).is_empty();
            assert_eq!(published, publishes, "{differences:?}: {class:?}");
        }
    }
}

/// AC7 and AC8 (last clause): the response is the same bytes with capture on and off, each pair served in one kernel state: ready, starting, writer held, and slot full (F22). A second pass during an outstanding batch is refused `queue_full` and retains nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_response_is_identical_whatever_capture_and_the_kernel_are_doing() {
    let window = [
        opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
        opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
    ];
    let (baseline_handler, _baseline_dir, _) = capture_handler(capture_config(false), true).await;
    let baseline = pass(&baseline_handler, transform_with(&window, "base-1")).await;
    let second_baseline = pass(&baseline_handler, transform_with(&window, "base-2")).await;

    // Kernel ready.
    let (handler, _dir, _) = capture_handler(capture_config(true), true).await;
    assert_eq!(
        pass(&handler, transform_with(&window, "base-1")).await,
        baseline
    );
    settle(&handler).await;

    // Kernel starting: the pass returns the same bytes and the units stay pending.
    let (starting_off, _starting_off_dir, _) = capture_handler(capture_config(false), false).await;
    let starting_baseline = pass(&starting_off, transform_with(&window, "base-1")).await;
    let (starting, _starting_dir, _) = capture_handler(capture_config(true), false).await;
    assert_eq!(
        pass(&starting, transform_with(&window, "base-1")).await,
        starting_baseline
    );
    settle(&starting).await;
    assert_eq!(report(&starting)["kernel_unavailable"], 1);

    // Writer busy: another commit holds the writer; the response does not wait for it.
    let (busy, _busy_dir, _) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&busy);
    let (release, held) = mpsc::channel::<()>();
    let (started_tx, started_rx) = mpsc::channel::<()>();
    let holder = std::thread::spawn({
        let store = Arc::clone(&store);
        move || {
            store
                .commit(
                    kernel::CommitIntent {
                        producer: "source-capture-test".to_owned(),
                        operation_key: "hold-writer".to_owned(),
                        request_digest: "0".repeat(64),
                        actor: "test".to_owned(),
                        cause: "hold".to_owned(),
                    },
                    |_| {
                        started_tx.send(()).unwrap();
                        held.recv().unwrap();
                        Ok(String::new())
                    },
                )
                .unwrap();
        }
    });
    started_rx.recv().unwrap();
    let started = Instant::now();
    assert_eq!(
        pass(&busy, transform_with(&window, "base-1")).await,
        baseline
    );
    assert!(
        started.elapsed() < CAPTURE_TEST_RESPONSE_BOUND,
        "the response waited on the held writer"
    );
    release.send(()).unwrap();
    holder.join().unwrap();
    settle(&busy).await;

    // Slot full: the first batch is held inside publication; a second pass is refused and answers the same bytes.
    let (full, _full_dir, _) = capture_handler(capture_config(true), true).await;
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go_rx = Arc::new(Mutex::new(go_rx));
    let entered_tx = Arc::new(Mutex::new(entered_tx));
    *full.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
        entered_tx.lock().unwrap().send(()).unwrap();
        go_rx.lock().unwrap().recv().unwrap();
    }));
    assert_eq!(
        pass(&full, transform_with(&window, "base-1")).await,
        baseline
    );
    tokio::task::spawn_blocking(move || entered_rx.recv().unwrap())
        .await
        .unwrap();
    let retained = report(&full)["retained_bytes"].as_u64().unwrap();
    assert_eq!(
        pass(&full, transform_with(&window, "base-2")).await,
        second_baseline
    );
    assert_eq!(report(&full)["refused_queue_full"], 1);
    assert_eq!(
        report(&full)["retained_bytes"].as_u64().unwrap(),
        retained,
        "the refused handoff retained nothing"
    );
    assert_eq!(report(&full)["active"], 1);
    go_tx.send(()).unwrap();
    settle(&full).await;
    assert_eq!(report(&full)["retained_bytes"], 0);
    assert_eq!(report(&full)["completed"], 1);
}

const CAPTURE_TEST_RESPONSE_BOUND: Duration = Duration::from_secs(3);

/// AC8, window form: a 33-unit window publishes 32 and reports one deferred; the next pass publishes the deferred unit first.
#[tokio::test]
async fn a_33_unit_window_publishes_32_and_the_next_pass_publishes_the_deferred_one() {
    let (handler, _dir, _) = capture_handler(capture_config(true), true).await;
    let window: Vec<Value> = (0..=MAX_SOURCE_BATCH_UNITS)
        .map(|index| {
            opencode_user(
                &format!("msg_{index:03}"),
                1_700_000_000_000 + index as u64,
                &format!("message {index}"),
            )
        })
        .collect();
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    assert_eq!(
        live(&store, OccurrenceClass::Messages).len(),
        MAX_SOURCE_BATCH_UNITS
    );
    assert_eq!(report(&handler)["units_deferred"], 1);
    assert!(report(&handler)["oldest_deferred_age_ms"].is_u64());

    pass(&handler, transform_with(&window, "base-2")).await;
    settle(&handler).await;
    assert_eq!(
        live(&store, OccurrenceClass::Messages).len(),
        MAX_SOURCE_BATCH_UNITS + 1
    );
    assert_eq!(
        report(&handler)["units_memo_skipped"].as_u64().unwrap(),
        MAX_SOURCE_BATCH_UNITS as u64
    );
    assert!(report(&handler)["oldest_deferred_age_ms"].is_null());
}

/// R1 liveness (F6): kernel `Starting` on pass N leaves the unit pending, and pass N+1 with the kernel ready publishes it.
#[tokio::test]
async fn a_unit_pending_behind_a_starting_kernel_publishes_on_the_next_ready_pass() {
    let (handler, dir, _) = capture_handler(capture_config(true), false).await;
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "first")];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["kernel_unavailable"], 1);
    // Both paths of the default list. A job that ends ahead of its reads drops them behind the slot, so the count can trail it.
    settle_panicked(&handler, || count(&handler, "documents_refused") > 0).await;
    assert_eq!(report(&handler)["documents_refused"], 2);
    handler
        .kernel
        .open(
            dir.path().join("kernel"),
            StoreOpenPolicy::default(),
            handler.cancel.clone(),
        )
        .await;
    pass(&handler, transform_with(&window, "base-2")).await;
    settle(&handler).await;
    assert_eq!(
        live(&kernel_store(&handler), OccurrenceClass::Messages).len(),
        1
    );
}

/// D2 and OQ5: an OpenCode user message edited in place keeps its identity and revision, so its changed bytes conflict, become terminal, and are never offered to the kernel again; the original bytes stay published.
#[tokio::test]
async fn changed_bytes_under_one_identity_are_terminal_and_never_retried() {
    let (handler, _dir, _) = capture_handler(capture_config(true), true).await;
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "original")],
            "base-1",
        ),
    )
    .await;
    settle(&handler).await;
    let edited = [opencode_user(
        "msg_u1",
        1_700_000_000_000,
        "edited in place",
    )];
    pass(&handler, transform_with(&edited, "base-2")).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_identity_conflict"], 1);
    let store = kernel_store(&handler);
    let tip = store.tip().unwrap();
    pass(&handler, transform_with(&edited, "base-3")).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_identity_conflict"], 1);
    assert_eq!(store.tip().unwrap(), tip);
    let rows = live(&store, OccurrenceClass::Messages);
    assert_eq!(rows.len(), 1);
    assert_eq!(bytes_of(&store, &rows[0]), "original");
}

async fn capture_job(
    handler: &Handler,
    project: &Path,
    session_id: &str,
    window: &[Value],
) -> source_capture::Count {
    handler
        .source_capture
        .offer(source_capture::Offer {
            profile: SerializerProfile::OpencodeAiSdk,
            session_id: session_id.to_owned(),
            project: kernel_routes::ProjectBinding::new(project),
            window: window.iter().cloned().map(Arc::new).collect(),
            epoch: handler.source_capture.epoch(),
            documents: None,
            candidates: false,
            transient_tools: Default::default(),
            transient_answers: TransientAnswers::default(),
        })
        .unwrap()
        .into_job(
            Arc::clone(&handler.kernel),
            Arc::clone(&handler.capture_commit_gate),
            handler.cancel.clone(),
        )
        .unwrap()
        .run()
        .await
}

/// The session identity scopes memo entries, so equal message ids and text in two sessions publish independently and each session's next pass hits its own memo entry.
#[tokio::test]
async fn equal_native_ids_in_two_sessions_publish_and_memoize_apart() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let window = |session: &str| {
        [json!({
            "info": { "id": "msg_u1", "sessionID": session, "role": "user",
                      "time": { "created": 1_700_000_000_000u64 } },
            "parts": [{ "type": "text", "text": "same id, same text" }],
        })]
    };
    for _ in 0..2 {
        for session in ["ses_a", "ses_b"] {
            let end = capture_job(&handler, &project, session, &window(session)).await;
            assert_eq!(end, source_capture::Count::Completed);
        }
    }
    assert_eq!(report(&handler)["units_published"], 2);
    assert_eq!(report(&handler)["units_memo_skipped"], 2);
    assert_eq!(report(&handler)["units_replayed"], 0);
    let sessions: std::collections::BTreeSet<String> =
        live(&kernel_store(&handler), OccurrenceClass::Messages)
            .iter()
            .map(|row| identity_of(row)[2].1.to_owned())
            .collect();
    assert_eq!(sessions, ["ses_a".to_owned(), "ses_b".to_owned()].into());
}

/// A message id containing the memo key separator U+001F receives a terminal refusal, preserving the encodable sibling's memo entry: the sibling publishes once and is a memo hit on the next pass.
#[tokio::test]
async fn an_identity_that_does_not_encode_never_shadows_a_memo_entry() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let window = [
        opencode_user("msg_ok", 1_700_000_000_000, "encodable"),
        opencode_user("msg_ok\u{1f}0", 1_700_000_000_000, "encodable"),
    ];
    for _ in 0..2 {
        let end = capture_job(&handler, &project, SESSION, &window).await;
        assert_eq!(end, source_capture::Count::Completed);
    }
    assert_eq!(report(&handler)["units_published"], 1);
    assert_eq!(report(&handler)["units_memo_skipped"], 1);
    assert!(report(&handler)["units_refused_terminal"].as_u64().unwrap() >= 1);
    let rows = live(&kernel_store(&handler), OccurrenceClass::Messages);
    assert_eq!(rows.len(), 1);
    assert_eq!(identity_of(&rows[0])[3], ("message_id", "msg_ok"));
}

#[tokio::test]
async fn a_secret_bearing_unit_is_terminal_and_its_siblings_publish() {
    const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let window = [
        opencode_user("msg_secret", 1_700_000_000_000, &format!("token {SECRET}")),
        opencode_user("msg_clean", 1_700_000_000_001, "a clean sibling"),
    ];
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(
        end,
        source_capture::Count::Completed,
        "{}",
        report(&handler)
    );
    assert_eq!(report(&handler)["units_published"], 1);
    assert_eq!(report(&handler)["units_refused_terminal"], 1);
    assert_eq!(report(&handler)["kernel_error"], 0);

    let store = kernel_store(&handler);
    let tip = store.tip().unwrap();
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::Completed);
    assert_eq!(report(&handler)["units_memo_skipped"], 2);
    assert_eq!(store.tip().unwrap(), tip);
    let rows = live(&store, OccurrenceClass::Messages);
    assert_eq!(rows.len(), 1);
    assert_eq!(bytes_of(&store, &rows[0]), "a clean sibling");
}

#[tokio::test]
async fn a_changed_repeat_in_one_window_counts_one_identity_conflict() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let window = [
        opencode_user("msg_twice", 1_700_000_000_000, "first bytes"),
        opencode_user("msg_twice", 1_700_000_000_000, "first bytes"),
        opencode_user("msg_twice", 1_700_000_000_000, "second bytes"),
    ];
    for _ in 0..2 {
        let end = capture_job(&handler, &project, SESSION, &window).await;
        assert_eq!(end, source_capture::Count::Completed);
    }
    assert_eq!(report(&handler)["units_published"], 1);
    assert_eq!(report(&handler)["units_identity_conflict"], 1);
    assert_eq!(report(&handler)["units_memo_skipped"], 1);
    let store = kernel_store(&handler);
    let rows = live(&store, OccurrenceClass::Messages);
    assert_eq!(rows.len(), 1);
    assert_eq!(bytes_of(&store, &rows[0]), "first bytes");
}

/// The window passes the offer's charge, but its units repeat a 1 MiB message id: their copies exceed the budget, so the job stops adapting, publishes nothing, and releases every charge.
#[tokio::test]
async fn unit_copies_past_the_budget_end_resident_short_and_publish_nothing() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let parts: Vec<Value> = (0..64)
        .map(|_| json!({ "type": "text", "text": "" }))
        .collect();
    let window = [json!({
        "info": { "id": "m".repeat(1 << 20), "sessionID": SESSION, "role": "user",
                  "time": { "created": 1_700_000_000_000u64 } },
        "parts": parts,
    })];
    let tip = kernel_store(&handler).tip().unwrap();
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::RefusedResidentShort);
    assert_eq!(report(&handler)["retained_bytes"], 0);
    assert_eq!(kernel_store(&handler).tip().unwrap(), tip);
}

/// C4: shutdown with a batch in flight accepts no new handoff, lets the batch finish, and releases the slot and the charge; a job that panics releases them too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn shutdown_drains_an_in_flight_batch_and_a_panicking_job_releases_its_slot() {
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "drained")];

    let (panicking, _panic_dir, _) = capture_handler(capture_config(true), true).await;
    *panicking.source_capture.before_publish.lock().unwrap() =
        Some(Arc::new(|| panic!("injected worker panic")));
    pass(&panicking, transform_with(&window, "base-1")).await;
    settle_panicked(&panicking, || report(&panicking)["worker_panicked"] == 1).await;
    assert_eq!(report(&panicking)["worker_panicked"], 1);
    assert_eq!(report(&panicking)["retained_bytes"], 0);
    assert_eq!(report(&panicking)["active"], 0);
    *panicking.source_capture.before_publish.lock().unwrap() = None;
    pass(&panicking, transform_with(&window, "base-2")).await;
    settle(&panicking).await;
    assert_eq!(
        live(&kernel_store(&panicking), OccurrenceClass::Messages).len(),
        1,
        "the slot is free again after the panic"
    );

    let (handler, _dir, _) = capture_handler(capture_config(true), true).await;
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go_rx = Arc::new(Mutex::new(go_rx));
    let entered_tx = Arc::new(Mutex::new(entered_tx));
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
        entered_tx.lock().unwrap().send(()).unwrap();
        go_rx.lock().unwrap().recv().unwrap();
    }));
    pass(&handler, transform_with(&window, "base-1")).await;
    tokio::task::spawn_blocking(move || entered_rx.recv().unwrap())
        .await
        .unwrap();
    let store = kernel_store(&handler);
    let handler = Arc::new(handler);
    let shutdown = tokio::spawn({
        let handler = Arc::clone(&handler);
        async move { handler.shutdown().await }
    });
    while !handler.cancel.is_cancelled() {
        tokio::task::yield_now().await;
    }
    // A later window is charged, but its job is refused once admission has closed.
    let later = [opencode_user("msg_u2", 1_700_000_000_500, "too late")];
    let request = handler.test_client_prepare_request(transform_with(&later, "base-2"));
    let mut outcome = handler
        .handle_transform_for_test(test_route(7), request)
        .await;
    let after = outcome
        .take_after_response()
        .expect("the later window is charged");
    assert!(
        !shutdown.is_finished(),
        "shutdown waits for the in-flight batch"
    );
    go_tx.send(()).unwrap();
    shutdown.await.unwrap().unwrap();
    assert!(handler.source_capture.is_idle());
    after.run();
    assert_eq!(report(&handler)["refused_shutting_down"], 1);
    assert_eq!(
        report(&handler)["discarded"],
        1,
        "the in-flight batch stopped cooperatively"
    );
    assert!(handler.source_capture.is_idle());
    assert_eq!(report(&handler)["retained_bytes"], 0);
    assert_eq!(report(&handler)["admitted"], 1);
    assert!(
        live(&store, OccurrenceClass::Messages)
            .iter()
            .all(|row| identity_of(row)[3] != ("message_id", "msg_u2"))
    );
}

/// AC6 (AE6): after publication and a kernel reopen, no captured unit is visible to AutoInject and no memory decision was created.
#[tokio::test]
async fn captured_units_create_no_decision_and_stay_hidden_from_auto_inject_after_reopen() {
    let (handler, dir, _) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let decisions_before = store
        .slice_as_of(store.tip().unwrap())
        .unwrap()
        .decisions
        .len();
    let window = [
        opencode_user("msg_u1", 1_700_000_000_000, "remember this fact"),
        opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
    ];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let captured: Vec<String> = [OccurrenceClass::Messages, OccurrenceClass::RawToolSpans]
        .into_iter()
        .flat_map(|class| live(&store, class))
        .map(|row| row.object_id)
        .collect();
    assert!(!captured.is_empty());
    drop(store);
    drop(handler);
    let reopened = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
    let tip = reopened.tip().unwrap();
    let visible = reopened
        .visible_as_of_in_scope(Surface::AutoInject, tip, Some(&captured), None)
        .unwrap();
    assert!(
        visible.rows.is_empty(),
        "a captured unit is visible to AutoInject"
    );
    assert_eq!(
        reopened.slice_as_of(tip).unwrap().decisions.len(),
        decisions_before,
        "capture created a memory decision"
    );
}

/// AC18: no counter or health field carries unit text, and every refusal path leaves only codes and counts.
#[tokio::test]
async fn the_capture_report_carries_no_unit_text() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    for (base, text) in [
        ("base-1", SENTINEL.to_owned()),
        ("base-2", format!("{SENTINEL} changed")),
    ] {
        let window = [opencode_user("msg_sentinel_u1", 1_700_000_000_000, &text)];
        pass(&handler, transform_with(&window, base)).await;
        settle(&handler).await;
    }
    assert_eq!(report(&handler)["units_identity_conflict"], 1);
    // Adapter and window-too-large refusals report through the same counters.
    let binding = kernel_routes::ProjectBinding::new(&project);
    let offer = |window: &[Arc<Value>]| {
        handler.source_capture.offer(source_capture::Offer {
            profile: SerializerProfile::OpencodeAiSdk,
            session_id: SESSION.to_owned(),
            project: binding.clone(),
            window: window.to_vec(),
            epoch: handler.source_capture.epoch(),
            documents: None,
            candidates: false,
            transient_tools: Default::default(),
            transient_answers: TransientAnswers::default(),
        })
    };
    let foreign = vec![Arc::new(json!({
        "info": { "id": "msg_sentinel_u2", "sessionID": SENTINEL, "role": "user",
                  "time": { "created": 1_700_000_000_001u64 } },
        "parts": [{ "type": "text", "text": SENTINEL }],
    }))];
    let job = offer(&foreign)
        .unwrap()
        .into_job(
            Arc::clone(&handler.kernel),
            Arc::clone(&handler.capture_commit_gate),
            handler.cancel.clone(),
        )
        .unwrap();
    assert_eq!(job.run().await, source_capture::Count::Completed);
    assert_eq!(
        report(&handler)["adapter_refused"],
        1,
        "the record names another session"
    );
    let huge = vec![Arc::new(json!(SENTINEL.repeat(2 * 1024 * 1024)))];
    assert!(offer(&huge).is_none());
    assert_eq!(report(&handler)["refused_window_too_large"], 1);
    let health = handler.health().await;
    let text = format!("{} {:?}", report(&handler), health.metrics);
    assert!(!text.contains(SENTINEL), "{text}");
    assert!(!text.contains("msg_sentinel"), "{text}");
    assert!(!text.contains(binding.digest()), "{text}");
}

#[tokio::test]
async fn the_capture_report_reaches_host_status_field_for_field() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "hello")];
    assert_eq!(
        capture_job(&handler, &project, SESSION, &window).await,
        source_capture::Count::Completed
    );
    let metrics = handler.health().await.metrics.expect("context metrics");
    let composite = host_runtime::HealthReport {
        status: host_runtime::HealthStatus::Ok,
        detail: None,
        metrics: Some(json!({
            "components": { "context": { "status": "ok", "metrics": metrics.clone() } }
        })),
    };
    let status: Value = serde_json::from_slice(&host_runtime::host_status_response_json(
        &composite,
        json!({ "state": "healthy" }),
        None,
    ))
    .unwrap();
    let forwarded = &status["metrics"]["components"]["context"]["metrics"]["source_capture"];
    assert_eq!(forwarded, &metrics["source_capture"]);
    assert_eq!(forwarded["units_published"], 1);
}

fn pi_row(id: &str, parent: Option<&str>, message: Value) -> Value {
    json!({ "type": "message", "id": id, "parentId": parent, "message": message })
}

/// The route of the pass is asked, and no other route of the session: what a pass on a route that names a principal leaves
/// out, a pass of the same window on one that names nobody publishes, and a further pass on the first adds nothing.
#[tokio::test]
async fn a_later_pass_under_no_name_leaves_the_source_that_a_named_pass_left_out() {
    // Fails where the gate asks the session's first or newest route.
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let (named, unnamed) = (test_route(7), test_route(8));
    for (route, principal) in [(named, Some("alice")), (unnamed, None)] {
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
        bound.config = capture_config(true);
        bound.principal = principal.map(str::to_owned);
        handler.bind_route(route, bound);
    }
    let window = [opencode_user(
        "msg_u1",
        1_000,
        "Cut the release on Thursday.",
    )];
    for (at, (route, sources)) in [(named, 0), (unnamed, 1), (named, 1)]
        .into_iter()
        .enumerate()
    {
        let request = transform_with(&window, &format!("base-{at}"));
        pass_on(&handler, route, request).await;
        settle(&handler).await;
        let held = live(&kernel_store(&handler), OccurrenceClass::Messages);
        assert_eq!(held.len(), sources, "pass {at}");
    }
}

/// A Pi window whose rows carry the native entry type and parent publishes its user text and each tool result text item.
#[tokio::test]
async fn a_pi_window_publishes_user_text_and_tool_results() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    bound.config = capture_config(true);
    handler.bind_route(test_route(7), bound);
    let rows = vec![
        pi_row(
            "pi-u1",
            None,
            json!({ "role": "user", "content": "list the files", "timestamp": 1_700_000_000_000u64 }),
        ),
        pi_row(
            "pi-a1",
            Some("pi-u1"),
            json!({ "role": "assistant", "timestamp": 1_700_000_000_100u64, "stopReason": "toolUse",
                    "usage": {}, "content": [
                        { "type": "text", "text": "Listing." },
                        { "type": "toolCall", "id": "call_ls", "name": "bash", "arguments": { "command": "ls" } }
                    ] }),
        ),
        pi_row(
            "pi-t1",
            Some("pi-a1"),
            json!({ "role": "toolResult", "toolCallId": "call_ls", "toolName": "bash", "isError": false,
                    "timestamp": 1_700_000_000_200u64,
                    "content": [ { "type": "text", "text": "Cargo.toml\nsrc\n" } ] }),
        ),
    ];
    let decoded =
        codec::pi::decode_pi_rows(&rows.iter().cloned().map(Arc::new).collect::<Vec<_>>()).unwrap();
    let messages: Vec<IngressMessage> = decoded.messages;
    let mut request = request_with_usage(messages, 1_000, 200_000);
    request["serializer_profile"] = json!("pi");
    request["native_messages"] = json!(rows);
    request["base_revision"] = json!("base-1");
    pass(&handler, request).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let messages = live(&store, OccurrenceClass::Messages);
    assert!(
        messages
            .iter()
            .any(|row| bytes_of(&store, row) == "list the files")
    );
    let tools = live(&store, OccurrenceClass::RawToolSpans);
    assert_eq!(tools.len(), 1);
    assert_eq!(bytes_of(&store, &tools[0]), "Cargo.toml\nsrc\n");
    assert_eq!(identity_of(&tools[0])[3], ("parent_message_id", "pi-a1"));
}

pub(super) fn pi_request(rows: &[Value], base: &str) -> Value {
    let decoded =
        codec::pi::decode_pi_rows(&rows.iter().cloned().map(Arc::new).collect::<Vec<_>>()).unwrap();
    let mut request = request_with_usage(decoded.messages, 1_000, 200_000);
    request["serializer_profile"] = json!("pi");
    request["native_messages"] = json!(rows);
    request["base_revision"] = json!(base);
    request
}

/// OQ19 measurement, run by hand: `cargo nextest run -p daemon --all-features --run-ignored only -E 'test(capture_latency)' --no-capture`. For an OpenCode and a Pi workload, interleaves capture-disabled and capture-enabled passes over one window and reports response medians, p95, spread, and the capture batch's writer hold.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn capture_latency_measurement() {
    const RUNS: usize = 10;
    let opencode: Vec<Value> = (0..24u64)
        .flat_map(|index| {
            let mut assistant = opencode_assistant_with_tools(
                &format!("msg_a{index:03}"),
                1_700_000_001_000 + index * 2_000,
            );
            for part in assistant["parts"].as_array_mut().unwrap() {
                if let Some(call) = part["callID"].as_str().map(str::to_owned) {
                    part["callID"] = json!(format!("{call}_{index}"));
                }
            }
            [
                opencode_user(
                    &format!("msg_u{index:03}"),
                    1_700_000_000_000 + index * 2_000,
                    &"user text ".repeat(40),
                ),
                assistant,
            ]
        })
        .collect();
    let pi: Vec<Value> = (0..24u64)
        .flat_map(|index| {
            let stamp = 1_700_000_000_000 + index * 2_000;
            let (user, assistant, result) = (
                format!("pi-u{index}"),
                format!("pi-a{index}"),
                format!("pi-t{index}"),
            );
            let call = format!("call_{index}");
            [
                pi_row(
                    &user,
                    None,
                    json!({ "role": "user", "content": "user text ".repeat(40), "timestamp": stamp }),
                ),
                pi_row(
                    &assistant,
                    Some(&user),
                    json!({ "role": "assistant", "timestamp": stamp + 100, "stopReason": "toolUse",
                            "usage": {}, "content": [
                                { "type": "text", "text": "Listing." },
                                { "type": "toolCall", "id": call, "name": "bash", "arguments": {} }
                            ] }),
                ),
                pi_row(
                    &result,
                    Some(&assistant),
                    json!({ "role": "toolResult", "toolCallId": call, "toolName": "bash", "isError": false,
                            "timestamp": stamp + 200,
                            "content": [ { "type": "text", "text": "output line\n".repeat(20) } ] }),
                ),
            ]
        })
        .collect();
    for workload in ["opencode", "pi"] {
        let (off, _off_dir, project_off) = capture_handler(capture_config(false), true).await;
        let (on, _on_dir, project_on) = capture_handler(capture_config(true), true).await;
        if workload == "pi" {
            for (handler, project, enabled) in
                [(&off, &project_off, false), (&on, &project_on, true)]
            {
                let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
                bound.config = capture_config(enabled);
                handler.bind_route(test_route(7), bound);
            }
        }
        let mut samples: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        for run in 0..RUNS {
            for (arm, handler) in [(0, &off), (1, &on)] {
                let base = format!("base-{run}");
                let request = if workload == "pi" {
                    pi_request(&pi, &base)
                } else {
                    transform_with(&opencode, &base)
                };
                let started = Instant::now();
                pass(handler, request).await;
                samples[arm].push(started.elapsed().as_secs_f64() * 1_000.0);
                settle(handler).await;
            }
        }
        for (arm, label) in [(0, "capture off"), (1, "capture on")] {
            let mut values = samples[arm].clone();
            values.sort_by(f64::total_cmp);
            let median = values[values.len() / 2];
            let p95 = values[(values.len() * 95).div_ceil(100) - 1];
            eprintln!(
                "capture latency {workload} {label}: median {median:.2} ms, p95 {p95:.2} ms, min {:.2} ms, max {:.2} ms, runs {}",
                values[0],
                values[values.len() - 1],
                values.len()
            );
        }
        eprintln!(
            "capture writer hold {workload}: last {} max {} published {}",
            report(&on)["publish_ms_last"],
            report(&on)["publish_ms_max"],
            report(&on)["units_published"]
        );
    }
}

/// C5: a delete that lands after the handoff invalidates the job under the commit gate; it publishes nothing, and the next pass captures the window again. The delete of another session, as of a subagent that has ended, leaves the job as it is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_delete_after_the_handoff_publishes_nothing_for_the_queued_window() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let other = binding_with_harness(project.to_str().unwrap(), "opencode", "ses_other");
    handler.bind_route(test_route(8), other);
    let (entered, go) = park_source_publish(&handler);
    let window = [opencode_user(
        "msg_u1",
        1_700_000_000_000,
        "deleted before publication",
    )];
    pass(&handler, transform_with(&window, "base-1")).await;
    wait_parked(entered).await;
    assert_eq!(delete_session(&handler, SESSION).await["ok"], true);
    go.send(()).unwrap();
    settle(&handler).await;
    assert_eq!(report(&handler)["session_invalidated"], 1);
    // Both paths of the default list, which the job of the deleted session never came to.
    assert_eq!(report(&handler)["documents_refused"], 2);
    let store = kernel_store(&handler);
    assert!(live(&store, OccurrenceClass::Messages).is_empty());

    let (entered, go) = park_source_publish(&handler);
    pass(&handler, transform_with(&window, "base-2")).await;
    wait_parked(entered).await;
    let request = json!({ "method": "session.delete", "session_id": "ses_other" });
    let deleted = (handler.core).handle_session_delete_value(test_route(8), &request);
    assert_eq!(tool_body(deleted.await)["ok"], json!(true));
    go.send(()).unwrap();
    settle(&handler).await;
    assert_eq!(report(&handler)["session_invalidated"], 1);
    assert_eq!(live(&store, OccurrenceClass::Messages).len(), 1);
}

/// The publication takes a gate that an earlier holder's panic poisoned, holds it while it publishes, and the
/// window's one source is live. Where it panics at that gate nothing is published, and where it gives the gate up
/// the gate is free at the commit. The gate keeps the id of a session deleted ahead of the panic, and its poison
/// lifts no fence: a window handed off ahead of a deletion publishes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_window_is_published_behind_a_panic_under_the_capture_commit_gate() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    poison_the_gate_behind_a_deletion(&handler, &project).await;
    let gate = Arc::clone(&handler.capture_commit_gate);
    let held = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&held);
    *handler
        .source_capture
        .between_screen_and_commit
        .lock()
        .unwrap() = Some(Arc::new(move || {
        let taken = matches!(gate.try_lock(), Err(std::sync::TryLockError::WouldBlock));
        seen.lock().unwrap().push(taken);
    }));
    let window = [opencode_user(
        "msg_u1",
        1_700_000_000_000,
        "said behind the panic",
    )];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    assert_eq!(live(&store, OccurrenceClass::Messages).len(), 1);
    assert_eq!(*held.lock().unwrap(), [true]);
    assert_the_gate_kept_the_deleted_session(&handler).await;

    let (entered, go) = park_source_publish(&handler);
    let later = [opencode_user(
        "msg_u2",
        1_700_000_000_001,
        "said ahead of the deletion",
    )];
    pass(&handler, transform_with(&later, "base-2")).await;
    wait_parked(entered).await;
    let request = json!({"method": "session.delete", "session_id": SESSION});
    let deleted = handler
        .core
        .handle_session_delete_value(test_route(7), &request)
        .await;
    assert_eq!(tool_body(deleted)["ok"], json!(true));
    go.send(()).unwrap();
    settle(&handler).await;
    assert!(handler.capture_commit_gate.is_poisoned());
    assert!(live(&store, OccurrenceClass::Messages).is_empty());
    assert_eq!(report(&handler)["session_invalidated"], 1);
}

/// A deletion takes three poisoned memos past their poison, so it ends as a whole one does: it answers `ok`, and a
/// publication handed off ahead of it publishes nothing. Where it panics at either memo ahead of its advance of the
/// epoch, the window goes live behind the recovered gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_delete_at_poisoned_memos_leaves_nothing_to_a_queued_window() {
    let (handler, _dir, _) = capture_handler(capture_config(true), true).await;
    let (entered, go) = park_source_publish(&handler);
    let window = [opencode_user(
        "msg_u1",
        1_700_000_000_000,
        "deleted before publication",
    )];
    pass(&handler, transform_with(&window, "base-1")).await;
    wait_parked(entered).await;
    poison(&handler.capture_memo);
    poison(&handler.native_capture);
    handler.named_files.poison_for_test();
    let deleted = handler
        .core
        .handle_session_delete_value(
            test_route(7),
            &json!({"method": "session.delete", "session_id": SESSION}),
        )
        .await;
    assert_eq!(tool_body(deleted)["ok"], json!(true));
    go.send(()).unwrap();
    settle(&handler).await;
    let store = kernel_store(&handler);
    assert!(live(&store, OccurrenceClass::Messages).is_empty());
    assert_eq!(report(&handler)["session_invalidated"], 1);
}

/// A pass that runs while a deletion waits for a memo, its store commit behind it, has its window fenced. A pass
/// behind the deletion publishes. Where the epoch advances ahead of the wait, the first window goes live too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_window_handed_off_while_a_delete_waits_for_a_memo_is_not_published() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let (entered, go) = park_source_publish(&handler);
    let window = |text: &str| [opencode_user("msg_u1", 1_700_000_000_000, text)];
    let beside = async {
        pass(
            &handler,
            transform_with(&window("said beside the delete"), "base-1"),
        )
        .await;
        wait_parked(entered).await;
    };
    let behind = async |()| {
        go.send(()).unwrap();
        settle(&handler).await;
    };
    let deleted = (7, project.as_path(), SESSION);
    around_a_delete_at_the_native_memo(&handler, deleted, beside, behind).await;
    let store = kernel_store(&handler);
    assert_eq!(report(&handler)["session_invalidated"], 1);
    assert!(live(&store, OccurrenceClass::Messages).is_empty());
    *handler.source_capture.before_publish.lock().unwrap() = None;
    pass(
        &handler,
        transform_with(&window("said behind the delete"), "base-2"),
    )
    .await;
    settle(&handler).await;
    assert_eq!(live(&store, OccurrenceClass::Messages).len(), 1);
}

/// C3: a budget spent before the kernel writer is acquired commits nothing; the response was already returned, and the slot and charges are released.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_spent_budget_before_the_writer_commits_nothing() {
    let (handler, _dir, _) = capture_handler(capture_config(true), true).await;
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(|| {
        std::thread::sleep(source_capture::CAPTURE_BUDGET + Duration::from_millis(100))
    }));
    let store = kernel_store(&handler);
    let tip = store.tip().unwrap();
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "too slow")];
    let started = Instant::now();
    pass(&handler, transform_with(&window, "base-1")).await;
    assert!(started.elapsed() < CAPTURE_TEST_RESPONSE_BOUND);
    for _ in 0..1_000 {
        if handler.source_capture.is_idle() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(report(&handler)["deadline"], 1);
    assert_eq!(store.tip().unwrap(), tip);
    assert_eq!(report(&handler)["retained_bytes"], 0);
}

/// A budget spent before the kernel writer is acquired drops the pass's document reads with its window: both configured reads, the text and the missing file, count as `documents_refused`, and nothing of the document reaches the kernel.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_spent_budget_counts_the_document_reads_it_drops() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(|| {
        std::thread::sleep(source_capture::CAPTURE_BUDGET + Duration::from_millis(100))
    }));
    let store = kernel_store(&handler);
    let tip = store.tip().unwrap();
    document_pass(&handler, "base-1").await;
    for _ in 0..1_000 {
        if handler.source_capture.is_idle() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(report(&handler)["deadline"], 1);
    assert_eq!(
        report(&handler)["documents_refused"],
        2,
        "{}",
        report(&handler)
    );
    // A governed document in the tree does not make this pass commit.
    assert_eq!(store.tip().unwrap(), tip, "capture committed");
    assert!(live_document(&store, "ARCHITECTURE.md").is_empty());
}

/// F5: another writer publishes a unit between the handoff and this batch. Equal bytes and context replay; another sensitivity conflicts, and that unit becomes terminal.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_concurrent_publication_of_a_unit_replays_or_conflicts() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_seed", 1_700_000_000_000, "seed")],
            "base-0",
        ),
    )
    .await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let binding = kernel_routes::ProjectBinding::new(&project);
    let session = crate::harness_sources::SessionIdentity {
        project_id: binding.digest().to_owned(),
        harness: crate::harness_sources::Harness::OpenCode,
        session_id: SESSION.to_owned(),
    };
    for (base, sensitivity, message, outcome) in [
        (
            "base-1",
            kernel::Sensitivity::Sensitive,
            "msg_same",
            "units_replayed",
        ),
        (
            "base-2",
            kernel::Sensitivity::Normal,
            "msg_other",
            "units_identity_conflict",
        ),
    ] {
        let record = opencode_user(message, 1_700_000_000_100, "raced");
        let unit = crate::harness_sources::opencode_units(&session, &record)
            .unwrap()
            .remove(0);
        let (store, scope_id) = (Arc::clone(&store), binding.scope_id());
        *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
            crate::harness_sources::SourcePublisher {
                kernel: &store,
                domain_id: "harness-capture",
                scope_id: Some(&scope_id),
                egress: kernel::ProviderEgress::LocalOnly,
                sensitivity,
            }
            .publish(&unit, now_ms())
            .unwrap();
        }));
        pass(&handler, transform_with(&[record], base)).await;
        settle(&handler).await;
        assert_eq!(report(&handler)[outcome], 1, "{outcome}");
        *handler.source_capture.before_publish.lock().unwrap() = None;
    }
    let tip = store.tip().unwrap();
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_other", 1_700_000_000_100, "raced")],
            "base-3",
        ),
    )
    .await;
    settle(&handler).await;
    assert_eq!(
        store.tip().unwrap(),
        tip,
        "the terminal unit is never offered again"
    );
    assert_eq!(report(&handler)["units_identity_conflict"], 1);
    assert_eq!(
        report(&handler)["units_memo_skipped"],
        1,
        "the memo, not a second kernel conflict, answers for the terminal unit"
    );
}

/// F25: a revision that leads the clock is a retryable refusal; the unit waits as pending, and the report shows its age.
#[tokio::test]
async fn a_revision_lead_leaves_the_unit_pending() {
    let (handler, _dir, _) = capture_handler(capture_config(true), true).await;
    let ahead = now_ms() as u64 + 2 * 60 * 60 * 1_000;
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_ahead", ahead, "from the future")],
            "base-1",
        ),
    )
    .await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_refused_retryable"], 1);
    assert!(report(&handler)["oldest_deferred_age_ms"].is_u64());
    // A pending unit is offered to the kernel again on the next pass.
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_ahead", ahead, "from the future")],
            "base-2",
        ),
    )
    .await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_refused_retryable"], 2);
    assert_eq!(report(&handler)["units_memo_skipped"], 0);
    assert!(live(&kernel_store(&handler), OccurrenceClass::Messages).is_empty());
}

/// C2: the supervisor's own budget refuses a second window while the first holds most of it, and retains nothing for the refusal.
#[tokio::test]
async fn a_window_past_the_remaining_budget_is_refused_resident_short() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let window = vec![Arc::new(json!("x".repeat(9 * 1024 * 1024)))];
    let offer = || {
        handler.source_capture.offer(source_capture::Offer {
            profile: SerializerProfile::OpencodeAiSdk,
            session_id: SESSION.to_owned(),
            project: binding.clone(),
            window: window.clone(),
            epoch: handler.source_capture.epoch(),
            documents: None,
            candidates: false,
            transient_tools: Default::default(),
            transient_answers: TransientAnswers::default(),
        })
    };
    let held = offer().expect("the first window fits");
    let retained = report(&handler)["retained_bytes"].as_u64().unwrap();
    assert!(offer().is_none());
    assert_eq!(report(&handler)["refused_resident_short"], 1);
    assert_eq!(report(&handler)["retained_bytes"], retained);
    drop(held);
    assert_eq!(report(&handler)["retained_bytes"], 0);
}

/// AC10 (U3): Pi rows that carry their entry's `type` and `parentId` publish their tool results, rows without them are counted adapter refusals, and the wire response is the same bytes either way; `codec::pi::tests::re_rendered_rows_carry_no_entry_identity` pins the rows the daemon re-renders.
#[tokio::test]
async fn pi_entry_identity_on_the_row_decides_capture_and_never_the_response() {
    let rows = |identity: bool| -> Vec<Value> {
        let mut rows = vec![
            pi_row(
                "pi-u1",
                None,
                json!({ "role": "user", "content": "list the files", "timestamp": 1_700_000_000_000u64 }),
            ),
            pi_row(
                "pi-a1",
                Some("pi-u1"),
                json!({ "role": "assistant", "timestamp": 1_700_000_000_100u64, "stopReason": "toolUse",
                        "usage": {}, "content": [
                            { "type": "toolCall", "id": "call_ls", "name": "bash", "arguments": {} }
                        ] }),
            ),
            pi_row(
                "pi-t1",
                Some("pi-a1"),
                json!({ "role": "toolResult", "toolCallId": "call_ls", "toolName": "bash", "isError": false,
                        "timestamp": 1_700_000_000_200u64,
                        "content": [ { "type": "text", "text": "Cargo.toml\n" }, { "type": "text", "text": "src\n" } ] }),
            ),
        ];
        if !identity {
            for row in &mut rows {
                let row = row.as_object_mut().unwrap();
                row.remove("type");
                row.remove("parentId");
            }
        }
        rows
    };
    let mut responses = Vec::new();
    for identity in [true, false] {
        let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = capture_config(true);
        handler.bind_route(test_route(7), bound);
        // The wire response: the recipe the daemon returns, before a client applies it.
        let request = handler.test_client_prepare_request(pi_request(&rows(identity), "base-1"));
        let mut outcome = handler
            .handle_transform_for_test(test_route(7), request)
            .await;
        let after = outcome.take_after_response();
        let PreparedOutcome::Response(bytes) = outcome else {
            panic!("unexpected outcome {outcome:?}");
        };
        let mut response: Value = serde_json::from_slice(&bytes).unwrap();
        for field in ["timings", "output_revision", "previous_output_revision"] {
            response.as_object_mut().unwrap().remove(field);
        }
        responses.push(response);
        after.expect("the window is charged").run();
        settle(&handler).await;
        let tools = live(&kernel_store(&handler), OccurrenceClass::RawToolSpans);
        if identity {
            assert_eq!(tools.len(), 2, "one unit per tool result text item");
            assert_eq!(report(&handler)["adapter_refused"], 0);
        } else {
            assert!(tools.is_empty());
            assert_eq!(report(&handler)["adapter_refused"], 3);
        }
    }
    assert_eq!(responses[0], responses[1]);
}

/// I1 and I4: a Pi user row that reaches the daemon first without the plugin's record, from an older plugin or a pass whose pairing failed, and then with `userTyped: false`, or first with it and then without it, is served both times; the memo skips the unit offered again, with no replay and no identity conflict, and the Kernel's row keeps the class of its first admission. A first pass with the record admits the unit as untrusted repository text and answers as a first pass without it, and a kept row comes back as submitted. A member of another value is one adapter refusal and no unit.
#[tokio::test]
async fn a_pi_rows_record_decides_a_new_units_class_and_not_the_rest_of_the_response() {
    let rows = |member: Option<Value>| {
        let mut row = pi_row(
            "pi-tpl",
            None,
            json!({ "role": "user", "content": "Cut release branches from main every Tuesday.",
                    "timestamp": 1_700_000_000_000u64 }),
        );
        if let Some(member) = member {
            row["userTyped"] = member;
        }
        vec![row]
    };
    let admitted = |project: &std::path::Path, handler: &Handler| -> Vec<String> {
        let kernel = rusqlite::Connection::open_with_flags(
            project
                .parent()
                .unwrap()
                .join("kernel")
                .join("kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        live(&kernel_store(handler), OccurrenceClass::Messages)
            .iter()
            .map(|row| {
                kernel
                    .query_row(
                        "SELECT source_class FROM admission_decisions WHERE subject_object_id=?1",
                        [&row.object_id],
                        |row| row.get(0),
                    )
                    .unwrap()
            })
            .collect()
    };
    let mut responses = Vec::new();
    for first in [None, Some(json!(false))] {
        let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = capture_config(true);
        handler.bind_route(test_route(7), bound);
        let class = if first.is_none() {
            SourceClass::ExplicitUser
        } else {
            SourceClass::UntrustedRepoText
        };
        responses.push(pass(&handler, pi_request(&rows(first.clone()), "base-1")).await);
        settle(&handler).await;
        assert_eq!(admitted(&project, &handler), [class.as_str()]);
        // The same entry again, its row now carrying the record, or no longer: served, and the unit keeps its class.
        let tip = kernel_store(&handler).tip().unwrap();
        let second = if first.is_none() {
            Some(json!(false))
        } else {
            None
        };
        responses.push(pass(&handler, pi_request(&rows(second), "base-2")).await);
        settle(&handler).await;
        assert_eq!(
            kernel_store(&handler).tip().unwrap(),
            tip,
            "nothing new commits"
        );
        assert_eq!(admitted(&project, &handler), [class.as_str()]);
        assert_eq!(report(&handler)["adapter_refused"], 0);
        // The member enters neither the request digest nor the unit's identity, which keys the memo: the memo knows the unit of the second pass and skips it, the Kernel is not asked, and no identity conflicts.
        let count = |name: &str| report(&handler)[name].as_u64().unwrap();
        assert_eq!(count("units_identity_conflict"), 0);
        assert_eq!(count("units_memo_skipped"), 1);
        assert_eq!(count("units_replayed"), 0);
        if first.is_none() {
            for member in [json!(true), json!("/release v2"), Value::Null] {
                // An entry the store has not seen: a unit read from the refused row would be admitted, and the memo could not skip it.
                let mut refused = rows(Some(member));
                refused[0]["id"] = json!("pi-refused");
                pass(&handler, pi_request(&refused, "base-3")).await;
                settle(&handler).await;
            }
            assert_eq!(report(&handler)["adapter_refused"], 3);
            assert_eq!(admitted(&project, &handler), [class.as_str()]);
        }
    }
    // The client applies the recipe to its own rows, so a kept row is the row it submitted, also in a second pass, which holds a first pass's output whose row differs in the member alone; the wire answer is the rest.
    let applied =
        |response: &mut Value| response.as_object_mut().unwrap().remove("native_messages");
    for (index, member) in [(1, Some(json!(false))), (2, Some(json!(false))), (3, None)] {
        let kept = applied(&mut responses[index]).unwrap();
        assert_eq!(
            kept[2],
            rows(member)[0],
            "a kept row is the submitted row, pass {index}"
        );
    }
    applied(&mut responses[0]);
    assert_eq!(
        responses[0], responses[2],
        "the record changes nothing outside the kept rows"
    );
}

/// C2: the memo keys and digests a job builds are copies the budget charges. A window whose adapter copies fit the remaining budget but whose keys do not ends resident short and publishes nothing.
#[tokio::test]
async fn identity_keys_past_the_remaining_budget_end_resident_short() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let filler = vec![Arc::new(json!("x".repeat(9 * 1024 * 1024)))];
    let held = handler
        .source_capture
        .offer(source_capture::Offer {
            profile: SerializerProfile::OpencodeAiSdk,
            session_id: SESSION.to_owned(),
            project: binding,
            window: filler,
            epoch: handler.source_capture.epoch(),
            documents: None,
            candidates: false,
            transient_tools: Default::default(),
            transient_answers: TransientAnswers::default(),
        })
        .expect("the filler fits");
    let parts: Vec<Value> = (0..9_000)
        .map(|_| json!({ "type": "text", "text": "" }))
        .collect();
    let window = [json!({
        "info": { "id": "m".repeat(500), "sessionID": SESSION, "role": "user",
                  "time": { "created": 1_700_000_000_000u64 } },
        "parts": parts,
    })];
    let tip = kernel_store(&handler).tip().unwrap();
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::RefusedResidentShort);
    assert_eq!(kernel_store(&handler).tip().unwrap(), tip);
    assert_eq!(report(&handler)["units_published"], 0);
    drop(held);
    assert_eq!(report(&handler)["retained_bytes"], 0);
}

/// D13: a same-key conflict inside the commit makes that unit terminal and leaves its sibling pending, so the report shows the sibling's age and the next pass publishes it from the memo's pending set.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_conflict_in_the_commit_leaves_the_sibling_pending() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_seed", 1_700_000_000_000, "seed")],
            "base-0",
        ),
    )
    .await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let binding = kernel_routes::ProjectBinding::new(&project);
    let session = crate::harness_sources::SessionIdentity {
        project_id: binding.digest().to_owned(),
        harness: crate::harness_sources::Harness::OpenCode,
        session_id: SESSION.to_owned(),
    };
    let raced = opencode_user("msg_raced", 1_700_000_000_100, "raced");
    let unit = crate::harness_sources::opencode_units(&session, &raced)
        .unwrap()
        .remove(0);
    let (racing_store, scope_id) = (Arc::clone(&store), binding.scope_id());
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
        crate::harness_sources::SourcePublisher {
            kernel: &racing_store,
            domain_id: "harness-capture",
            scope_id: Some(&scope_id),
            egress: kernel::ProviderEgress::LocalOnly,
            sensitivity: kernel::Sensitivity::Normal,
        }
        .publish(&unit, now_ms())
        .unwrap();
    }));
    let window = [
        raced,
        opencode_user("msg_sibling", 1_700_000_000_200, "a clean sibling"),
    ];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_identity_conflict"], 1);
    assert_eq!(report(&handler)["kernel_error"], 1);
    assert!(
        report(&handler)["oldest_deferred_age_ms"].is_u64(),
        "the sibling waits as pending: {}",
        report(&handler)
    );
    *handler.source_capture.before_publish.lock().unwrap() = None;
    pass(&handler, transform_with(&window, "base-2")).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_published"], 2);
    assert_eq!(
        report(&handler)["units_memo_skipped"],
        1,
        "the memo answers for the terminal unit"
    );
    assert_eq!(report(&handler)["oldest_deferred_age_ms"], Value::Null);
    let published: Vec<String> = live(&store, OccurrenceClass::Messages)
        .iter()
        .map(|row| identity_of(row)[3].1.to_owned())
        .collect();
    assert!(
        published.contains(&"msg_sibling".to_owned()),
        "{published:?}"
    );
}

/// An assistant turn whose one `bash` call settled at `end` with `output`.
fn opencode_rerun(end: u64, output: &str) -> Value {
    json!({
        "info": { "id": "msg_rerun", "sessionID": SESSION, "role": "assistant",
                  "time": { "created": 1_700_000_000_000u64, "completed": end + 10 } },
        "parts": [
            { "type": "tool", "callID": "call_rerun", "tool": "bash",
              "state": { "status": "completed", "output": output, "input": { "command": "cargo test" },
                         "metadata": { "exit": 0, "truncated": false },
                         "time": { "start": end - 5, "end": end } } },
        ],
    })
}

/// AC14 through the capture path (`replay_after_memo_loss`, `reversed_generation_delivery`): the OpenCode call re-runs in place with a new `state.time.end`. Generation 1 publishes; after a restart empties the memo, generation 2 retires it in its own commit; a window still showing generation 1 replays and retires nothing; an older generation that never published is superseded and terminal. The call keeps exactly one live generation throughout.
#[tokio::test]
async fn a_rerun_keeps_one_live_generation_across_a_restart() {
    let (handler, _dir, _project) = capture_handler(capture_config(true), true).await;
    let user = opencode_user("msg_u1", 1_700_000_000_000, "run the tests");
    let live_generations = |store: &KernelStore| -> Vec<String> {
        live(store, OccurrenceClass::RawToolSpans)
            .iter()
            .filter(|row| identity_of(row)[4] == ("tool_call_id", "call_rerun"))
            .map(|row| identity_of(row)[5].1.to_owned())
            .collect()
    };
    pass(
        &handler,
        transform_with(
            &[
                user.clone(),
                opencode_rerun(1_700_000_001_000, "1 failed\n"),
            ],
            "base-1",
        ),
    )
    .await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    assert_eq!(live_generations(&store), ["1700000001000"]);

    handler.source_capture.forget_memo_for_test();
    pass(
        &handler,
        transform_with(
            &[user.clone(), opencode_rerun(1_700_000_002_000, "ok\n")],
            "base-2",
        ),
    )
    .await;
    settle(&handler).await;
    assert_eq!(live_generations(&store), ["1700000002000"]);

    handler.source_capture.forget_memo_for_test();
    let tip = store.tip().unwrap();
    pass(
        &handler,
        transform_with(
            &[user, opencode_rerun(1_700_000_001_000, "1 failed\n")],
            "base-3",
        ),
    )
    .await;
    settle(&handler).await;
    assert_eq!(
        store.tip().unwrap(),
        tip,
        "a redelivered generation commits nothing"
    );
    assert_eq!(live_generations(&store), ["1700000002000"]);

    // A generation older than the live one that never published is superseded, retains nothing, and is not offered again.
    let stale = [
        opencode_user("msg_u1", 1_700_000_000_000, "run the tests"),
        opencode_rerun(1_700_000_001_500, "flaky\n"),
    ];
    // While a commit under the live one is not recorded as acknowledged, it settles nothing.
    commit_unrecorded(&store);
    pass(&handler, transform_with(&stale, "base-unrecorded")).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_superseded"], 0);
    store.fail_commit_record_writes_for_test(false);
    let tip = store.tip().unwrap();
    pass(&handler, transform_with(&stale, "base-4")).await;
    settle(&handler).await;
    assert_eq!(store.tip().unwrap(), tip);
    assert_eq!(report(&handler)["units_superseded"], 1);
    pass(&handler, transform_with(&stale, "base-5")).await;
    settle(&handler).await;
    assert_eq!(
        report(&handler)["units_superseded"],
        1,
        "a superseded unit is terminal"
    );
    assert_eq!(live_generations(&store), ["1700000002000"]);
}

pub(super) async fn delete_session(handler: &Handler, session_id: &str) -> Value {
    delete_on(&handler.core, test_route(7), session_id).await
}

pub(super) async fn delete_on(
    core: &Arc<HandlerCore>,
    route: RouteHandle,
    session_id: &str,
) -> Value {
    let outcome = core
        .handle_session_delete_value(
            route,
            &json!({ "method": "session.delete", "session_id": session_id }),
        )
        .await;
    match outcome {
        PreparedOutcome::Response(bytes) => serde_json::from_slice(&bytes).unwrap(),
        PreparedOutcome::Error { code, message } => json!({ "error": code, "message": message }),
        other => panic!("unexpected outcome {other:?}"),
    }
}

/// The retirement of `session` as `session.delete` runs it: its pages, then the hand-over of the artifacts they named, which comes behind a page that failed too.
fn retire_pages(
    store: &KernelStore,
    session: source_capture::CapturedSession<'_>,
    page_rows: NonZeroUsize,
    pages: usize,
) -> Result<bool, kernel::KernelError> {
    let mut artifacts = HashSet::new();
    let retired = source_capture::retire_session_pages(
        store,
        session,
        page_rows,
        pages,
        &mut artifacts,
        &mut || Ok(()),
    );
    source_capture::hand_over(store, &artifacts);
    retired
}

/// The live captured descriptors naming `session_id`, across both classes.
fn live_for_session(store: &KernelStore, session_id: &str) -> Vec<LiveDescriptor> {
    [OccurrenceClass::Messages, OccurrenceClass::RawToolSpans]
        .into_iter()
        .flat_map(|class| live(store, class))
        .filter(|row| identity_of(row)[2] == ("session_id", session_id))
        .collect()
}

/// Whether each of `rows` is read by its evidence id. A read gives the exact bytes, and a refusal says that the evidence is unavailable.
fn evidence_is_live(store: &KernelStore, rows: &[LiveDescriptor]) -> Vec<bool> {
    let read = |row: &LiveDescriptor| {
        let read = store.read_artifact(&ArtifactHandle {
            digest: row.detail.artifact_digest.clone(),
            evidence_id: row.detail.evidence_id.clone(),
        });
        match read {
            Ok(bytes) => {
                let digest = kernel::source_identity::payload_id(&bytes);
                assert_eq!(digest, row.detail.artifact_digest);
                true
            }
            Err(error) => {
                let unavailable = kernel::ArtifactErrorKind::ReferenceUnavailable;
                assert_eq!(error.kind(), unavailable);
                false
            }
        }
    };
    rows.iter().map(read).collect()
}

/// The file that holds the bytes `row` captured.
fn object_of(dir: &Path, row: &LiveDescriptor) -> PathBuf {
    let (shard, name) = row.detail.artifact_digest.split_at(2);
    dir.join("kernel/artifacts/objects").join(shard).join(name)
}

/// Registers a consumer that has passed every commit so far, as the projections of a running daemon have in time. A search projection would keep a source hold on the captures too; this one keeps none.
fn consumers_have_passed(store: &KernelStore) {
    store
        .commit(kernel_route_fixtures::intent("consumer"), |envelope| {
            envelope.register_outbox_consumer("passed", 1)?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    store.acknowledge_outbox("passed", tip, 1).unwrap();
}

/// Commits a live memory of `project` that cites the evidence of `row`.
fn cite(store: &KernelStore, project: &Path, memory: &str, row: &LiveDescriptor) {
    seed_memories(store, project, &[]);
    let scope_id = kernel_routes::ProjectBinding::new(project).scope_id();
    let mut decision =
        kernel_route_fixtures::memory_decision_spec(memory, &scope_id, "PROJECT_RULES", "A rule.");
    decision.evidence_id = Some(row.detail.evidence_id.clone());
    let intent = kernel_route_fixtures::intent(memory);
    store
        .commit(intent, |envelope| {
            envelope.insert_decision(decision.clone())?;
            Ok(String::new())
        })
        .unwrap();
}

/// AC5 and AC15 (`sc-delete-retires-before-memory-store-delete`, `sc-delete-retry-recovers-crash-between-stores`): `session.delete` retires every live `messages` and `raw_tool_spans` descriptor the session owns before the memory-store delete, and with them each capture of the session that no live row cites, that of a tool call's replaced run included: a read by its id is refused and, with every consumer past its descriptor and no pin on it, its object is gone. A capture that a live memory cites is read as before, until a delete behind that memory's end. Another session of the project keeps its descriptors, its captures, that of its own replaced run included, and the bytes the two sessions share. An application-fault cut between the Kernel commit and the memory-store delete (F23) leaves the memory rows; one retry answers `ok`, commits nothing new, and completes the delete. The cut runs in one process; process restart and power loss are not exercised.
#[tokio::test]
async fn session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let window = [
        opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
        opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
    ];
    // The runs of one call, the later in the earlier one's place, and a text that a memory will cite.
    let of_session = |run: Value| {
        let cited = opencode_user("msg_cited", 1_700_000_001_500, "keep each commit small");
        [&window[..], &[cited, run]].concat()
    };
    let store = kernel_store(&handler);
    let first = of_session(opencode_rerun(1_700_000_002_000, "one made-up failure\n"));
    pass(&handler, transform_with(&first, "base-1")).await;
    settle(&handler).await;
    let mut captured = live_for_session(&store, SESSION);
    let second = of_session(opencode_rerun(1_700_000_003_000, "no made-up failure\n"));
    pass(&handler, transform_with(&second, "base-2")).await;
    settle(&handler).await;
    let current = live_for_session(&store, SESSION);
    captured.retain(|row| !current.contains(row));
    assert_eq!(captured.len(), 1, "the call's first run was replaced");
    captured.extend(current);
    let is_cited = |row: &&LiveDescriptor| bytes_of(&store, row) == "keep each commit small";
    let cited = captured.iter().find(is_cited).unwrap().clone();
    captured.retain(|row| *row != cited);
    cite(&store, &project, "mem-citing", &cited);
    // Another session of the same project, captured through its own route.
    let mut other = binding_with_harness(project.to_str().unwrap(), "opencode", "ses_other");
    other.config = capture_config(true);
    handler.bind_route(test_route(8), other);
    let mut of_other = Vec::new();
    for (end, output) in [
        (1_700_000_002_000, "a second made-up failure\n"),
        (1_700_000_003_000, "no second made-up failure\n"),
    ] {
        let mut messages = [&window[..], &[opencode_rerun(end, output)]].concat();
        for message in &mut messages {
            message["info"]["sessionID"] = json!("ses_other");
        }
        let mut request = transform_with(&messages, output);
        request["session_id"] = json!("ses_other");
        pass_on(&handler, test_route(8), request).await;
        settle(&handler).await;
        of_other.extend(live_for_session(&store, "ses_other"));
    }
    let others = live_for_session(&store, "ses_other").len();
    assert!(captured.len() >= 6 && others >= 5, "{captured:?} {others}");
    consumers_have_passed(&store);
    let objects = |rows: &[LiveDescriptor]| -> Vec<bool> {
        let of_row = |row| object_of(dir.path(), row).exists();
        rows.iter().map(of_row).collect()
    };
    assert!(objects(&captured).iter().all(|stands| *stands));

    // F23, an application-fault cut: the Kernel retirement commits, then the delete returns before the memory store's delete of the session.
    handler
        .source_capture
        .stop_after_retirement
        .store(true, std::sync::atomic::Ordering::Release);
    let stopped = delete_session(&handler, SESSION).await;
    assert_eq!(stopped["error"], "injected_stop", "{stopped}");
    assert!(
        live_for_session(&store, SESSION).is_empty(),
        "the Kernel step committed"
    );
    let at_the_stop = (evidence_is_live(&store, &captured), objects(&captured));
    assert_eq!(at_the_stop.0, vec![false; captured.len()]);
    let tip = store.tip().unwrap();

    let retried = delete_session(&handler, SESSION).await;
    assert_eq!(retried["ok"], true, "{retried}");
    assert!(
        retried["deleted_rows"].as_u64().unwrap() > 0,
        "the memory rows were still there"
    );
    assert_eq!(store.tip().unwrap(), tip, "the retry retires nothing new");
    assert_eq!(
        live_for_session(&store, "ses_other").len(),
        others,
        "another session is untouched"
    );
    let live = |rows: &[LiveDescriptor]| evidence_is_live(&store, rows);
    assert_eq!((live(&captured), objects(&captured)), at_the_stop);
    let shared = |row: &LiveDescriptor| {
        let same =
            |other: &LiveDescriptor| other.detail.artifact_digest == row.detail.artifact_digest;
        of_other.iter().any(same)
    };
    let stand: Vec<bool> = captured.iter().map(shared).collect();
    assert_eq!(
        objects(&captured),
        stand,
        "the bytes of this session alone go"
    );
    assert_eq!(
        stand.iter().filter(|shared| !**shared).count(),
        2,
        "both runs"
    );
    assert_eq!(live(&of_other), vec![true; of_other.len()]);
    assert_eq!(live(std::slice::from_ref(&cited)), [true]);

    // The capture that a memory cited ends with the next delete behind that memory's end, also where an earlier page named it and kept it.
    let digest = kernel_routes::ProjectBinding::new(&project)
        .digest()
        .to_owned();
    let session = source_capture::CapturedSession {
        project_id: &digest,
        harness: "opencode",
        session_id: SESSION,
    };
    let (_, evidence) = store
        .preview(Instant::now() + Duration::from_secs(5), |preview| {
            preview.source_descriptor_evidence(&cited.object_id)
        })
        .unwrap()
        .1
        .unwrap();
    let kept = source_capture::session_page_intent(session, &[evidence]);
    store.commit(kept, |_| Ok(String::new())).unwrap();
    store
        .commit(kernel_route_fixtures::intent("end"), |envelope| {
            envelope.retire_decision("mem-citing")?;
            Ok(String::new())
        })
        .unwrap();
    let again = delete_session(&handler, SESSION).await;
    assert_eq!(again["ok"], true, "{again}");
    assert_eq!(live(std::slice::from_ref(&cited)), [false]);
    assert!(!object_of(dir.path(), &cited).exists());
    assert_eq!(live(&of_other), vec![true; of_other.len()]);

    // A page that is refused, here by a receipt under its key, keeps no earlier page's object from the collector: the delete answers the refusal, and the hand-over behind it takes what the page before it ended. The refused page is that of the other session's replaced run, keyed by the tip that the receipt's commit and the page of the live descriptors leave.
    let current = live_for_session(&store, "ses_other");
    let replaced = of_other.iter().find(|row| !current.contains(row)).unwrap();
    let (_, evidence) = store
        .preview(Instant::now() + Duration::from_secs(5), |preview| {
            preview.source_descriptor_evidence(&replaced.object_id)
        })
        .unwrap()
        .1
        .unwrap();
    let other = source_capture::CapturedSession {
        session_id: "ses_other",
        ..session
    };
    let tip = store.tip().unwrap() + 2;
    let page = source_capture::session_page_intent(other, &[evidence, format!("@{tip}")]);
    store.commit(page, |_| Ok(String::new())).unwrap();
    // Two messages of that session wait to be read. The delete ends them ahead of its first page: where that write reaches one and not the other, both wait with their text, none is counted and nothing is retired, and where a later page is refused, both have ended.
    let queue = handler.store().unwrap();
    for message_id in ["msg_waits", "msg_waits_too"] {
        let message = memory_store::memory_capture::CaptureSource {
            project: &digest,
            harness: "opencode",
            session_id: "ses_other",
            message_id,
            role: "user",
            text: "Keep each commit small.",
        };
        queue.enqueue_memory_capture(message, now_ms()).unwrap();
    }
    let waiting = || {
        let whole = "SELECT COUNT(*) FROM memory_capture_jobs WHERE session_id='ses_other' AND abandoned_at_ms IS NULL AND text='Keep each commit small.'";
        let read = |row: &rusqlite::Row| row.get::<_, i64>(0);
        let whole = queue
            .with_conn_for_test(|conn| conn.query_row(whole, [], read))
            .unwrap();
        let overview = queue
            .memory_capture_overview(now_ms(), &HashSet::new())
            .unwrap();
        (whole, overview.ended_since_open)
    };
    // The fault lets the first of the two writes through and ignores the second. It goes by the rows of this session: the
    // marks that the earlier deletions left are ended rows too, and with them the first write would be the one ignored.
    let ended = |of: &str| {
        let ended = format!(
            "SELECT COUNT(*) FROM memory_capture_jobs WHERE abandoned_at_ms IS NOT NULL AND session_id{of}'ses_other'"
        );
        let read = |row: &rusqlite::Row| row.get::<_, i64>(0);
        queue
            .with_conn_for_test(|conn| conn.query_row(&ended, [], read))
            .unwrap()
    };
    assert!(ended("<>") > 0 && ended("=") == 0);
    let fault = "CREATE TRIGGER kept BEFORE UPDATE ON memory_capture_jobs WHEN EXISTS(SELECT 1 FROM memory_capture_jobs WHERE abandoned_at_ms IS NOT NULL AND session_id='ses_other') BEGIN SELECT RAISE(IGNORE); END";
    queue.execute_tag_sql_for_test(fault).unwrap();
    let failed = delete_on(&handler.core, test_route(8), "ses_other").await;
    assert_eq!(failed["error"], "store_write_failed", "{failed}");
    let stands = (waiting(), live_for_session(&store, "ses_other").len());
    assert_eq!(stands, ((2, 0), others));
    let unavailable = crate::use_outcome_writer::LifecycleWrite::DeleteKernelUnavailable;
    assert_eq!(handler.use_outcome_lifecycle.get(unavailable), 0);
    queue.execute_tag_sql_for_test("DROP TRIGGER kept").unwrap();
    let refused = delete_on(&handler.core, test_route(8), "ses_other").await;
    assert_eq!(refused["error"], "source_retirement_failed", "{refused}");
    assert_eq!(waiting(), (0, 2));
    assert!(live_for_session(&store, "ses_other").is_empty());
    assert!(!object_of(dir.path(), &of_other[0]).exists());
    // The refusal is the replay: the tip stands, so the same page meets its receipt again.
    let one = NonZeroUsize::new(1).unwrap();
    let replayed = retire_pages(&store, other, one, usize::MAX);
    assert_eq!(replayed, Err(kernel::KernelError::Conflict));
    // It is a page of captures alone, whose descriptors have ended. What runs ahead of a page runs ahead of this one too.
    let mut fails = || Err(kernel::KernelError::Held);
    let none = &mut HashSet::new();
    let ahead =
        source_capture::retire_session_pages(&store, other, one, usize::MAX, none, &mut fails);
    assert_eq!(ahead, Err(kernel::KernelError::Held));
}

/// A delete that ends between the two stores leaves none of its session's waiting messages to anybody. One laid state holds
/// a typed message of the session, one with a prepared answer, one whose reading failed, and a typed one of another session
/// of the same project and harness. While the Kernel is starting the delete is refused, and all four wait as they were. With it open the delete
/// stops behind its Kernel step: the other session is handed its own message alone. The delete sent again answers `ok`,
/// and each message counts as ended once. Between the two deletes the session's message offered again is answered with its
/// job and stays unread, the ended ones count as neither failed nor given up, and the mark of a cleared text stands. The session has no captured source and
/// no use record. It rejects a delete with
/// no such write, a write ahead of the Kernel's answer, one that a page of the sources alone makes, one for the whole
/// project, one that passes over a prepared answer, and one that the repeat trips over or counts again.
#[tokio::test]
async fn a_delete_that_ends_between_the_stores_hands_out_no_waiting_message_of_its_session() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, project) = handler_with_store(producer, default_test_config());
    handler.kernel.set_expected(true);
    for (route, session, id, text) in [
        (7, SESSION, "typed", "Staging listens on port 4321."),
        (7, SESSION, "prepared", "Releases are cut on Mondays."),
        (7, SESSION, "failed", "The build cache lives in one place."),
        (8, "ses_other", "other", "Keep each commit small."),
    ] {
        let binding = SessionBinding {
            session: session.to_owned(),
            ..capture_binding(&project, "pi")
        };
        handler.bind_route(test_route(route), binding);
        let request = json!({"method": "memory.capture", "session_id": session,
            "messages": [{"id": id, "role": "user", "text": text}]});
        let taken = handler
            .handle_memory_capture(test_route(route), &request)
            .await;
        assert_eq!(tool_body(taken)["state"], "accepted");
    }
    let key = capture_key(&project);
    let queued = store.pending_memory_captures(&key, "pi", now_ms()).unwrap();
    let job = |id: &str| queued.iter().find(|job| job.message_id == id).unwrap();
    let plan = r#"{"version":3,"model":"custom-native/model","existing":[],"memories":[]}"#;
    store
        .prepare_memory_capture(job("prepared").row(), plan)
        .unwrap();
    let failed = job("failed").row();
    let retry_at = now_ms() + 60_000;
    assert!(
        !store
            .fail_memory_capture(failed, "model_failed", retry_at, true, now_ms())
            .unwrap()
    );
    // Each message as `id|text|prepared answer|state`, where the state of an ended one is the word it keeps. The status counts one under this word as neither failed nor pending.
    let messages = || queued_messages(&store);
    let ended = || {
        let overview = store
            .memory_capture_overview(now_ms(), &HashSet::new())
            .unwrap();
        (overview.ended_since_open, overview.given_up)
    };
    let counts = || {
        let status = json!({"method": "memory.capture.status", "session_id": "ses_other"});
        let status = tool_body(handler.handle_memory_capture_status(test_route(8), &status));
        ["pending", "prepared", "completed", "failed"].map(|count| status[count].as_u64().unwrap())
    };
    let clears = || {
        store
            .truncate_cleared_captures(Duration::from_secs(5))
            .unwrap()
    };

    let refused = delete_session(&handler, SESSION).await;
    assert_eq!(refused["error"], "kernel_unavailable", "{refused}");
    let whole = format!(
        "typed|Staging listens on port 4321.||waits\nprepared|Releases are cut on Mondays.|{plan}|waits\nfailed|The build cache lives in one place.||waits\nother|Keep each commit small.||waits"
    );
    assert_eq!(messages(), whole);
    assert_eq!((counts(), ended()), ([4, 1, 0, 1], (0, 0)));
    clears();
    assert!(
        !clears(),
        "no mark of a cleared text stands ahead of the cut"
    );

    let root = dir.path().join("kernel");
    handler
        .kernel
        .open(root, StoreOpenPolicy::default(), handler.cancel.clone())
        .await;
    handler
        .source_capture
        .stop_after_retirement
        .store(true, std::sync::atomic::Ordering::Release);
    let stopped = delete_session(&handler, SESSION).await;
    assert_eq!(stopped["error"], "injected_stop", "{stopped}");
    assert!(clears(), "the write set the mark of a cleared text");
    let again = json!({"method": "memory.capture", "session_id": SESSION,
        "messages": [{"id": "typed", "role": "user", "text": "Staging listens on port 4321."}]});
    let replayed = tool_body(handler.handle_memory_capture(test_route(7), &again).await);
    assert_eq!(
        replayed,
        json!({"state": "accepted", "jobs": [job("typed").job_id]})
    );
    let next = json!({"method": "memory.capture.next", "session_id": "ses_other",
        "model": "custom-native/model"});
    let work = tool_body(
        handler
            .handle_native_capture_next(test_route(8), &next)
            .await,
    );
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let handed: Vec<&Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| &message["text"])
        .collect();
    assert_eq!(handed, ["Keep each commit small."], "{}", messages());
    let others = "other|Keep each commit small.||waits";
    assert_eq!(
        messages(),
        format!(
            "typed|||dropped_by_user\nprepared|||dropped_by_user\nfailed|||dropped_by_user\n{others}"
        )
    );
    assert_eq!((counts(), ended()), ([1, 0, 0, 0], (3, 0)));
    assert!(work.get("given_up").is_none(), "{work}");

    let deleted = delete_session(&handler, SESSION).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    // The delete leaves its mark, which names no message and has no text.
    assert_eq!(messages(), format!("{others}\n|||dropped_by_user"));
    assert_eq!(ended(), (3, 0));
}

/// Every row of the queue as `id|text|prepared answer|state`, one to a line in the order they were queued. The state of
/// an ended row is the word it keeps.
pub(super) fn queued_messages(store: &MemoryStore) -> String {
    let rows = "SELECT group_concat(message_id||'|'||text||'|'||ifnull(prepared_json,'')||'|'||
        iif(commit_seq IS NOT NULL,'stored',iif(abandoned_at_ms IS NULL,'waits',last_error)),char(10) ORDER BY rowid)
        FROM memory_capture_jobs";
    let read = |row: &rusqlite::Row| row.get::<_, String>(0);
    store
        .with_conn_for_test(|conn| conn.query_row(rows, [], read))
        .unwrap()
}

/// Two projects each have a waiting message under one session id, and the first deletes its session. Where nothing proves
/// the session on the first's route, the delete is stopped between the stores and sent again: the second's message waits
/// as it was behind each, is handed out, and a later one is taken. Where the session has had a pass on the first alone,
/// the second's message has a prepared answer. A delete that is stopped there ends both messages: each row stands with
/// its id, with no text and no prepared answer. One that is not stopped stores no later message with no time of the second
/// either, and none said ahead of it once the daemon has started again: it leaves its mark in the second's queue too.
/// It rejects a write ahead of the Kernel's step that goes by the id alone or by the route's own rows alone, and a
/// delete that forgets the projects whose messages that write ended.
#[tokio::test]
async fn a_delete_ends_ahead_of_the_kernel_what_it_takes_of_another_project_and_no_more() {
    const THEIRS: &str = "Keep each commit small.";
    for (is_proven, is_cut) in [(false, true), (true, true), (true, false)] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, dir, project) = handler_with_store(producer, default_test_config());
        handler.kernel.set_expected(true);
        let (root, policy) = (dir.path().join("kernel"), StoreOpenPolicy::default());
        let opened = handler.kernel.open(root, policy, handler.cancel.clone());
        opened.await;
        let other = dir.path().join("other-project");
        std::fs::create_dir_all(&other).unwrap();
        for (route, root) in [(7, &project), (8, &other)] {
            let binding = SessionBinding {
                session: SESSION.to_owned(),
                ..capture_binding(root, "pi")
            };
            handler.bind_route(test_route(route), binding);
        }
        let row = format!(
            "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{SESSION}','{}',1);",
            canonical_root(&project).display()
        );
        store.execute_tag_sql_for_test(&row).unwrap();
        if is_proven {
            let commit = store.commit(SESSION, None, &CoreState::empty(), &ModuleMeta::default());
            commit.unwrap();
        }
        let offer = async |route: u16, id: &str, text: &str| {
            let request = json!({"method": "memory.capture", "session_id": SESSION,
                "messages": [{"id": id, "role": "user", "text": text}]});
            let taken = handler.handle_memory_capture(test_route(route), &request);
            tool_body(taken.await)["jobs"].as_array().map(Vec::len)
        };
        assert_eq!(offer(8, "theirs", THEIRS).await, Some(1));
        assert_eq!(offer(7, "own", "Staging listens on 4321.").await, Some(1));
        let waiting = || {
            [&project, &other].map(|root| {
                let waiting = store.pending_memory_captures(&capture_key(root), "pi", now_ms());
                let waiting = waiting.unwrap().into_iter();
                waiting.map(|job| job.text).collect::<Vec<_>>()
            })
        };
        let left = if is_proven { vec![] } else { vec![THEIRS] };
        if is_proven {
            let theirs = store.pending_memory_captures(&capture_key(&other), "pi", now_ms());
            let plan = r#"{"version":3,"model":"custom-native/model","existing":[],"memories":[]}"#;
            let frozen = store.prepare_memory_capture(theirs.unwrap()[0].row(), plan);
            assert_eq!(frozen.unwrap().as_deref(), Some(plan));
        }
        if is_cut {
            let stop = &handler.source_capture.stop_after_retirement;
            stop.store(true, std::sync::atomic::Ordering::Release);
            let stopped = delete_session(&handler, SESSION).await;
            assert_eq!(stopped["error"], "injected_stop", "{stopped}");
            if is_proven {
                let ended = "theirs|||dropped_by_user\nown|||dropped_by_user";
                assert_eq!(queued_messages(&store), ended);
            }
            assert_eq!(waiting(), [vec![], left.clone()]);
        }
        let deleted = delete_session(&handler, SESSION).await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        assert_eq!(waiting(), [vec![], left], "{is_proven}");
        if is_proven && is_cut {
            continue;
        }
        let later = offer(8, "later", "Releases are cut on Mondays.").await;
        assert_eq!(later, Some(usize::from(!is_proven)));
        let marked = [&project, &other].map(|root| {
            store
                .session_deleted_at(SESSION, &[capture_key(root)])
                .unwrap()
        });
        assert!(marked[0].is_some(), "the route's own");
        assert_eq!(marked[1], marked[0].filter(|_| is_proven), "the other's");
        if !is_proven {
            let next = json!({"method": "memory.capture.next", "session_id": SESSION,
                "model": "custom-native/model"});
            let work = handler.handle_native_capture_next(test_route(8), &next);
            let work = tool_body(work.await);
            let prompt = work["prompt"].as_str().unwrap_or_default();
            assert!(prompt.contains(THEIRS), "{work}");
        }
    }
}

/// The memory store's sweep comes behind the Kernel's step. Where it fails, the delete answers `store_write_failed` with
/// the session's sources retired and its waiting message ended, and the session is captured as before: a new message of it
/// gets a job. The delete sent again answers `ok` and counts the new message alone. It rejects a sweep that takes the
/// ended message for a waiting one, and a failed delete whose session is no longer captured.
#[tokio::test]
async fn a_delete_whose_sweep_fails_has_ended_what_waited_and_takes_new_messages() {
    let config = DaemonConfig {
        memory_auto_capture: true,
        ..capture_config(true)
    };
    let (handler, _dir, _project) = capture_handler(config, true).await;
    let window = [opencode_user(
        "msg_u1",
        1_700_000_000_000,
        "please run the tests",
    )];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let (store, queue) = (kernel_store(&handler), handler.store().unwrap());
    assert!(!live_for_session(&store, SESSION).is_empty());
    let offer = async |id: &str| {
        let request = json!({"method": "memory.capture", "session_id": SESSION,
            "messages": [{"id": id, "role": "user", "text": format!("Keep commit {id} small.")}]});
        let taken = tool_body(handler.handle_memory_capture(test_route(7), &request).await);
        taken["jobs"].as_array().unwrap().len()
    };
    let counts = || {
        let overview = queue
            .memory_capture_overview(now_ms(), &HashSet::new())
            .unwrap();
        (overview.waiting, overview.ended_since_open)
    };
    assert_eq!((offer("waits").await, counts()), (1, (1, 0)));
    let fault = "CREATE TRIGGER sweep_fault BEFORE DELETE ON memory_capture_jobs BEGIN SELECT RAISE(ABORT,'kept'); END";
    queue.execute_tag_sql_for_test(fault).unwrap();
    let failed = delete_session(&handler, SESSION).await;
    assert_eq!(failed["error"], "store_write_failed", "{failed}");
    assert!(live_for_session(&store, SESSION).is_empty());
    assert_eq!(counts(), (0, 1));
    assert_eq!((offer("later").await, counts()), (1, (1, 1)));
    queue
        .execute_tag_sql_for_test("DROP TRIGGER sweep_fault")
        .unwrap();
    let deleted = delete_session(&handler, SESSION).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(counts(), (0, 2));
}

/// What a hand-over to the collector meets fails nothing of the delete. With one unlink refused, the delete answers `ok`, each capture of the session is refused by its evidence id, and one object alone of those that nothing else holds still stands. With the writer busy for a hand-over's whole wait, here in the first one's unlink, the delete answers `ok` behind that one wait and leaves the others to the collector. With two unlinks that take more than half a wait each, every object goes, since each hand-over has a wait of its own. It rejects a delete that answers the collector's error, hand-overs that end at the first one, hand-overs that each wait anew, and hand-overs that share one wait.
#[tokio::test]
async fn a_failed_or_a_slow_hand_over_fails_nothing_of_a_session_delete() {
    for slow in [&[][..], &[5_100], &[2_600, 2_600]] {
        let (handler, dir, _project) = capture_handler(capture_config(true), true).await;
        let window = [
            opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
            opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
        ];
        pass(&handler, transform_with(&window, "base-1")).await;
        settle(&handler).await;
        let store = kernel_store(&handler);
        let captured = live_for_session(&store, SESSION);
        let objects: BTreeSet<PathBuf> = captured
            .iter()
            .map(|row| object_of(dir.path(), row))
            .collect();
        assert!(objects.len() >= 3, "{objects:?}");
        consumers_have_passed(&store);
        let mut unlinks = 0;
        let unlink = kernel::ArtifactStorageStep::Unlink;
        store.on_storage_step_for_test(unlink, move || {
            unlinks += 1;
            if let Some(wait) = slow.get(unlinks - 1) {
                std::thread::sleep(Duration::from_millis(*wait));
            }
            let refused = slow.is_empty() && unlinks == 1;
            refused.then(|| rustix::io::Errno::NOSPC.raw_os_error())
        });

        let deleted = delete_session(&handler, SESSION).await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        let live = evidence_is_live(&store, &captured);
        assert_eq!(live, vec![false; captured.len()]);
        let left = objects.iter().filter(|object| object.exists()).count();
        assert_eq!(left, [1, objects.len() - 1, 0][slow.len()]);
    }
}

/// The hand-overs of a `session.delete` come behind the release of the capture commit gate. With the first one held in its unlink, a `memory.capture` hand-in of another session is accepted, and the delete answers `ok` once the unlink goes on, with every object gone. It rejects a delete that hands over under the gate: a hand-in of any session would wait there for each artifact of the deleted one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_hand_in_of_another_session_is_answered_while_a_session_delete_hands_over() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let handler = Arc::new(handler);
    let window = [
        opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
        opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
    ];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let captured = live_for_session(&store, SESSION);
    consumers_have_passed(&store);
    let mut other = binding_with_harness(project.to_str().unwrap(), "opencode", "ses_other");
    other.config = citing_config(true);
    handler.bind_route(test_route(8), other);
    let (entered, held) = mpsc::channel();
    let (go, released) = mpsc::channel::<()>();
    let mut first = true;
    store.on_storage_step_for_test(kernel::ArtifactStorageStep::Unlink, move || {
        if std::mem::take(&mut first) {
            entered.send(()).unwrap();
            let _ = released.recv_timeout(Duration::from_secs(30));
        }
        None
    });

    let deleting = {
        let handler = Arc::clone(&handler);
        tokio::spawn(async move { delete_session(&handler, SESSION).await })
    };
    let reached = tokio::task::spawn_blocking(move || held.recv_timeout(Duration::from_secs(30)));
    reached.await.unwrap().expect("the first hand-over");
    let hand_in = json!({ "method": "memory.capture", "session_id": "ses_other",
        "messages": [{ "id": "msg_o1", "role": "user", "text": "a made-up line of another session" }] });
    let answer = handler.handle_memory_capture(test_route(8), &hand_in);
    let answer = tokio::time::timeout(Duration::from_secs(4), answer).await;
    let state = answer.map(|answer| tool_body(answer)["state"].clone());
    assert_eq!(state, Ok(json!("accepted")), "no wait for the hand-over");
    assert!(!deleting.is_finished(), "the unlink is still held");
    go.send(()).unwrap();
    let deleted = deleting.await.unwrap();
    assert_eq!(deleted["ok"], true, "{deleted}");
    let left = |row: &LiveDescriptor| object_of(dir.path(), row).exists();
    assert_eq!(captured.iter().filter(|row| left(row)).count(), 0);
}

/// A page of `session.delete` ends at most 128 descriptors. Its commit writes an outbox row for each descriptor and one for its capture, and a consumer takes a commit whole, so the largest page writes the 256 rows that it wrote while the captures outlived it. A session of 130 captures of distinct made-up text ends in two commits, of 128 descriptors with 256 outbox rows and of 2 with 4. It rejects a page of 256 descriptors.
#[tokio::test]
async fn a_session_delete_ends_at_most_128_descriptors_in_one_commit() {
    let (handler, dir, _project) = capture_handler(capture_config(true), true).await;
    for start in (0..130u64).step_by(26) {
        let window: Vec<Value> = (start..start + 26)
            .map(|index| {
                let text = format!("made-up line {index}");
                opencode_user(&format!("msg_{index}"), 1_700_000_000_000 + index, &text)
            })
            .collect();
        pass(&handler, transform_with(&window, &format!("base-{start}"))).await;
        settle(&handler).await;
    }
    let store = kernel_store(&handler);
    let captured = live_for_session(&store, SESSION);
    assert_eq!(captured.len(), 130);
    let deleted = delete_session(&handler, SESSION).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    let mut ended = BTreeMap::new();
    for row in &captured {
        let (_, states) = store
            .object_states(std::slice::from_ref(&row.object_id))
            .unwrap();
        let commit = states[0].as_ref().unwrap().object.invalidated_commit_seq;
        *ended.entry(commit.expect("ended")).or_insert(0) += 1;
    }
    let written = |commit: &i64| -> i64 {
        let rows = "SELECT COUNT(*) FROM outbox WHERE commit_seq=?1";
        kernel_db(dir.path())
            .query_row(rows, [commit], |row| row.get(0))
            .unwrap()
    };
    let pages: Vec<(usize, i64)> = ended
        .iter()
        .map(|(commit, descriptors)| (*descriptors, written(commit)))
        .collect();
    assert_eq!(pages, [(128, 256), (2, 4)]);
}

/// `session.delete` through a link, once the project's directory is removed, runs its Kernel step for the root that the session's lineage names: the sources captured there retire and the use-outcome record there is marked deleted. A session that went on under the link's spelling has sources under that as well, and they retire too.
#[cfg(unix)]
#[tokio::test]
async fn session_delete_through_a_link_to_a_removed_root_retires_what_the_session_captured_there() {
    for goes_on in [false, true] {
        let (handler, dir, project) = capture_handler(capture_config(true), true).await;
        let store = kernel_store(&handler);
        seed_memories(&store, &project, &[("mem-a", "Rule a.")]);
        let mut window = vec![
            opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
            opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
        ];
        pass(&handler, transform_with(&window, "base-1")).await;
        settle(&handler).await;
        handler.use_outcome_writes.settled().await;
        let digest_of = |root: &Path| kernel_routes::ProjectBinding::new(root).digest().to_owned();
        let owned = |digest: &str| {
            let rows = live_for_session(&store, SESSION);
            let of_root = |row: &&LiveDescriptor| identity_of(row)[0] == ("project_id", digest);
            rows.iter().filter(of_root).count()
        };
        let named = digest_of(&project);
        assert!(owned(&named) >= 4);
        let deleted_at = || {
            let records = store.served_set(&named, "opencode", SESSION).unwrap();
            let records = records.unwrap_or_default();
            assert_eq!(records.len(), 1);
            records[0].serve.deleted_at
        };
        assert_eq!(deleted_at(), None);

        std::os::unix::fs::symlink(dir.path(), dir.path().join("home")).unwrap();
        std::fs::remove_dir_all(&project).unwrap();
        let spelled = dir.path().join("home").join(project.file_name().unwrap());
        rebind(&handler, &spelled, capture_config(true));
        let through_link = digest_of(&spelled);
        assert_ne!(through_link, named);
        if goes_on {
            window.push(opencode_user("msg_u2", 1_700_000_002_000, "and once more"));
            pass(&handler, transform_with(&window, "base-2")).await;
            settle(&handler).await;
        }
        assert_eq!(owned(&through_link) > 0, goes_on);

        let deleted = delete_session(&handler, SESSION).await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        assert_eq!([owned(&named), owned(&through_link)], [0, 0]);
        assert!(deleted_at().is_some(), "the record is marked deleted");
    }
}

/// A project's directory is moved aside and a link to another project stands in its place, and that other project is removed. A route bound at the link behind that, as a restart or the plugin's delete binds one, reaches nothing of the other project's session: the delete, the status and a facade tool are refused, and the session keeps its rows, its captured sources and its use-outcome record. It rejects a bind that notes the name behind a link at the root's own entry as it does behind a link above the root.
#[cfg(unix)]
#[tokio::test]
async fn a_route_bound_at_a_link_in_its_roots_place_reaches_nothing_of_the_removed_project() {
    let (handler, dir, theirs) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    seed_memories(&store, &theirs, &[("mem-a", "Rule a.")]);
    let window = [
        opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
        opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
    ];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    handler.use_outcome_writes.settled().await;
    let digest = kernel_routes::ProjectBinding::new(&theirs)
        .digest()
        .to_owned();
    let memory = handler.store().unwrap();
    let held = || {
        let records = store.served_set(&digest, "opencode", SESSION).unwrap();
        let deleted_at: Vec<_> = records
            .unwrap_or_default()
            .iter()
            .map(|record| record.serve.deleted_at)
            .collect();
        let sources = live_for_session(&store, SESSION).len();
        (rows_of(&memory, SESSION), sources, deleted_at)
    };
    let before = held();
    assert_eq!(before.0.2, [canonical_root(&theirs).to_str().unwrap()]);
    assert!(before.1 >= 4, "{before:?}");
    assert_eq!(before.2, [None]);

    handler.unbind_route(test_route(7));
    let project = dir.path().join("replaced-project");
    std::fs::create_dir(&project).unwrap();
    replace_by_link(&project, &theirs);
    std::fs::remove_dir_all(&theirs).unwrap();
    rebind(&handler, &project, capture_config(true));
    for request in [status_with_segments(), delete_ses()] {
        let answer = answer_on(&handler, 7, request).await;
        assert_eq!(answer, ANOTHER_ROOTS_SESSION);
        assert_eq!(held(), before);
    }
    let note = call_facade_on_channel(&handler, 7, "eidnara_note", note_write()).await;
    let (code, message) = error_frame(note);
    assert_eq!(format!("{code}: {message}"), ANOTHER_ROOTS_SESSION);
    assert_eq!(held(), before);
}

/// OQ12 (fail closed): a Kernel still starting answers a retryable `kernel_unavailable`, and the memory store keeps the session; once the Kernel is ready, the retry completes.
#[tokio::test]
async fn session_delete_with_the_kernel_starting_deletes_nothing() {
    let (handler, dir, _project) = capture_handler(capture_config(true), false).await;
    handler.kernel.set_expected(true);
    assert_eq!(handler.kernel.state(), kernel_routes::KernelState::Starting);
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "hi")],
            "base-1",
        ),
    )
    .await;
    let refused = delete_session(&handler, SESSION).await;
    assert_eq!(refused["error"], "kernel_unavailable", "{refused}");
    // Once the Kernel is ready, the retry completes.
    handler
        .kernel
        .open(
            dir.path().join("kernel"),
            StoreOpenPolicy::default(),
            handler.cancel.clone(),
        )
        .await;
    assert_eq!(handler.kernel.state(), kernel_routes::KernelState::Ready);
    let deleted = delete_session(&handler, SESSION).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert!(
        deleted["deleted_rows"].as_u64().unwrap() > 0,
        "the refused delete left the session's rows: {deleted}"
    );
}

/// AC15 second clause (`sc-deleted-session-not-resurrected-by-queued-capture`): a delete that completes while a capture job is parked before its first publication drops the pending units. Released afterwards, the job rechecks its ticket under the gate, counts the session invalidated, and commits nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_delete_before_the_first_publication_drops_the_pending_capture() {
    let (handler, _dir, _project) = capture_handler(capture_config(true), true).await;
    let (entered, wait_entered) = mpsc::channel::<()>();
    let (release, wait_release) = mpsc::channel::<()>();
    let wait_release = Arc::new(Mutex::new(wait_release));
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
        entered.send(()).unwrap();
        wait_release.lock().unwrap().recv().unwrap();
    }));
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "secret plan")],
            "base-1",
        ),
    )
    .await;
    tokio::task::spawn_blocking(move || wait_entered.recv().unwrap())
        .await
        .unwrap();
    // The job is parked before it takes the gate; the delete runs to completion first.
    assert_eq!(delete_session(&handler, SESSION).await["ok"], true);
    let store = kernel_store(&handler);
    let tip = store.tip().unwrap();
    release.send(()).unwrap();
    *handler.source_capture.before_publish.lock().unwrap() = None;
    settle(&handler).await;
    assert_eq!(report(&handler)["session_invalidated"], 1);
    assert_eq!(
        store.tip().unwrap(),
        tip,
        "the released job commits nothing"
    );
    assert!(live_for_session(&store, SESSION).is_empty());
}

/// A pass that is refused on a root without the session's lineage offers nothing to capture. The control: the same window at the session's own root is captured.
#[tokio::test]
async fn a_pass_refused_on_another_root_queues_no_capture() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let own = [opencode_user(
        "msg_u1",
        1_700_000_000_000,
        "please run the tests",
    )];
    pass(&handler, transform_with(&own, "base-1")).await;
    settle(&handler).await;
    let elsewhere = dir.path().join("project-b");
    std::fs::create_dir_all(&elsewhere).unwrap();
    for (channel, root) in [(8, &elsewhere), (9, &project)] {
        let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", SESSION);
        bound.config = capture_config(true);
        handler.bind_route(test_route(channel), bound);
    }
    let store = kernel_store(&handler);
    let captured = || live_for_session(&store, SESSION).len();
    let before = (captured(), report(&handler));
    let theirs = [opencode_user(
        "msg_x1",
        1_700_000_000_000,
        "tidy the readme",
    )];
    let request = handler.test_client_prepare_request(transform_with(&theirs, "base-b"));
    let refused = handler
        .handle_transform_for_test(test_route(8), request)
        .await;
    assert_eq!(error_code(refused), "session_unresolved");
    settle(&handler).await;
    assert_eq!((captured(), report(&handler)), before);
    pass_on(&handler, test_route(9), transform_with(&theirs, "base-b")).await;
    settle(&handler).await;
    assert!(captured() > before.0);
}

/// D11 scope and the cut between pages: the delete retires exactly the bound project, harness, and session; the same session id under another project or another harness keeps its descriptors and its captures, those of replaced runs and revisions included. A retirement stopped after its first page has ended that page's captures and leaves the rest live, and one `session.delete` then answers `ok` with nothing of the session live; pages of one row walk another project's messages, tool results and replaced runs to the end, each capture in its descriptor's commit.
#[tokio::test]
async fn session_delete_retires_only_its_own_captures_and_recovers_a_stop_between_pages() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    // The same session id in another project.
    let elsewhere = dir.path().join("project-b");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let mut bound = binding_with_harness(elsewhere.to_str().unwrap(), "opencode", SESSION);
    bound.config = capture_config(true);
    handler.bind_route(test_route(8), bound);
    // The same session id under the Pi harness of the same project.
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    bound.config = capture_config(true);
    handler.bind_route(test_route(9), bound);
    let mut captured: Vec<LiveDescriptor> = Vec::new();
    // Each OpenCode session's tool call runs three times, a later run in the earlier one's place, and Pi's message takes three revisions.
    for run in [1, 2, 3] {
        let window = [
            opencode_user("msg_u1", 1_700_000_000_000, "please run the tests"),
            opencode_assistant_with_tools("msg_a1", 1_700_000_001_000),
            opencode_rerun(1_700_000_002_000 + run, &format!("made-up run {run}\n")),
        ];
        let base = format!("base-{run}");
        pass(&handler, transform_with(&window, &base)).await;
        settle(&handler).await;
        pass_on(&handler, test_route(8), transform_with(&window, &base)).await;
        settle(&handler).await;
        let message = json!({ "role": "user", "content": format!("pi words {run}"),
                              "timestamp": 1_700_000_000_000 + run });
        let rows = [pi_row("pi-u1", None, message)];
        pass_on(&handler, test_route(9), pi_request(&rows, &base)).await;
        settle(&handler).await;
        for row in live_for_session(&store, SESSION) {
            if !captured.contains(&row) {
                captured.push(row);
            }
        }
    }

    let digest = kernel_routes::ProjectBinding::new(&project)
        .digest()
        .to_owned();
    let owned = |row: &LiveDescriptor| {
        identity_of(row)[0] == ("project_id", digest.as_str())
            && identity_of(row)[1] == ("harness", "opencode")
    };
    let all = live_for_session(&store, SESSION);
    let mine = all.iter().filter(|row| owned(row)).count();
    let others = all.len() - mine;
    assert!(mine >= 4 && others >= 2, "{mine} {others}");
    let (of_mine, of_others): (Vec<_>, Vec<_>) = captured.into_iter().partition(&owned);
    let replaced = [of_mine.len() - mine, of_others.len() - others];
    assert_eq!(replaced, [2, 4], "two replaced in each session");
    let ended = |rows: &[LiveDescriptor]| {
        let live = evidence_is_live(&store, rows);
        live.iter().filter(|live| !**live).count()
    };

    // A retirement that stops after one page of two rows.
    let session = source_capture::CapturedSession {
        project_id: &digest,
        harness: "opencode",
        session_id: SESSION,
    };
    let done = retire_pages(&store, session, NonZeroUsize::new(2).unwrap(), 1).unwrap();
    assert!(!done);
    let remaining = live_for_session(&store, SESSION);
    let paged: Vec<LiveDescriptor> = all
        .iter()
        .filter(|row| owned(row) && !remaining.contains(row))
        .cloned()
        .collect();
    assert_eq!(paged.len(), 2);
    assert_eq!(evidence_is_live(&store, &paged), [false, false]);
    assert_eq!(ended(&of_mine), 2, "the page ended its own two captures");

    let deleted = delete_session(&handler, SESSION).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert!(
        deleted["deleted_rows"].as_u64().unwrap() > 0,
        "the memory rows waited for the retry"
    );
    let after = live_for_session(&store, SESSION);
    assert!(after.iter().all(|row| !owned(row)));
    assert_eq!(
        after.len(),
        others,
        "another project or harness keeps its captures"
    );
    assert_eq!([ended(&of_mine), ended(&of_others)], [of_mine.len(), 0]);

    // Pages of one row walk the other project's messages and tool results to the end and leave the Pi rows.
    let digest_b = kernel_routes::ProjectBinding::new(&elsewhere)
        .digest()
        .to_owned();
    let project_b = source_capture::CapturedSession {
        project_id: &digest_b,
        harness: "opencode",
        session_id: SESSION,
    };
    let (of_pi, of_b): (Vec<_>, Vec<_>) = of_others
        .into_iter()
        .partition(|row| identity_of(row)[1] == ("harness", "pi"));
    let tip = store.tip().unwrap();
    assert!(retire_pages(&store, project_b, NonZeroUsize::new(1).unwrap(), usize::MAX,).unwrap());
    assert_eq!([ended(&of_b), ended(&of_pi)], [of_b.len(), 0]);
    let commits = usize::try_from(store.tip().unwrap() - tip).unwrap();
    assert_eq!(commits, of_b.len(), "one commit ends one capture");
    let left = live_for_session(&store, SESSION);
    assert!(!left.is_empty());
    assert!(
        left.iter()
            .all(|row| identity_of(row)[1] == ("harness", "pi"))
    );
    let pi = source_capture::CapturedSession {
        harness: "pi",
        ..session
    };
    let one = NonZeroUsize::new(1).unwrap();
    assert!(retire_pages(&store, pi, one, usize::MAX).unwrap());
    assert_eq!(ended(&of_pi), of_pi.len(), "each revision of a message");
}

/// C8-style page receipts: a page's key and digest depend on the session's identity fields and the page's parts only, its ids and the tip of a page of captures without a live descriptor, so equal inputs give one key and any change gives another; committing the same page again replays.
#[tokio::test]
async fn session_retirement_pages_are_keyed_by_session_and_ids() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let digest = kernel_routes::ProjectBinding::new(&project)
        .digest()
        .to_owned();
    let session = |project_id, harness, session_id| source_capture::CapturedSession {
        project_id,
        harness,
        session_id,
    };
    let page = vec!["srcdesc:a:1".to_owned(), "srcdesc:b:1".to_owned()];
    let key =
        |session, page: &[String]| source_capture::session_page_intent(session, page).operation_key;
    let base = key(session(&digest, "opencode", SESSION), &page);
    assert_eq!(base, key(session(&digest, "opencode", SESSION), &page));
    for other in [
        key(session("other", "opencode", SESSION), &page),
        key(session(&digest, "pi", SESSION), &page),
        key(session(&digest, "opencode", "ses_2"), &page),
        key(session(&digest, "opencode", SESSION), &page[..1]),
    ] {
        assert_ne!(other, base);
    }

    // A page committed again replays.
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "hello")],
            "base-1",
        ),
    )
    .await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let ids: Vec<String> = live_for_session(&store, SESSION)
        .into_iter()
        .map(|row| row.object_id)
        .collect();
    let session = session(&digest, "opencode", SESSION);
    let intent = source_capture::session_page_intent(session, &ids);
    let retire = |envelope: &mut kernel::Envelope<'_>| {
        crate::harness_sources::retire_descriptors(envelope, &ids)
    };
    assert!(!store.commit(intent.clone(), retire).unwrap().replayed);
    assert!(store.commit(intent, retire).unwrap().replayed);
}

/// The harness capture stamps on a descriptor is the one `session.delete` retires by: a route whose claimed harness differs from its serializer profile's captures nothing.
#[tokio::test]
async fn a_route_claiming_another_harness_captures_nothing() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    bound.config = capture_config(true);
    handler.bind_route(test_route(7), bound);
    let store = kernel_store(&handler);
    let tip = store.tip().unwrap();
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "hello")],
            "base-1",
        ),
    )
    .await;
    settle(&handler).await;
    assert_eq!(report(&handler)["admitted"], 0);
    assert_eq!(store.tip().unwrap(), tip);
}

/// Retirement past one inventory snapshot: with one row per page, 24 captured descriptors take more pages than one snapshot lists. A bound of five pages retires exactly five rows and reports the inventory unfinished; a bound of eighteen more resumes from a fresh pass, crosses the snapshot boundary and ends one page short, unfinished again. The last page's retirement and a repeat that finds nothing left are refused while the commit record takes no write. Once it takes one, the hand-over of what those calls named takes the object of that page: a page names its artifacts ahead of its commit, whose error can stand for a durable one. A retry then confirms the completion and commits nothing. The completion is asserted for that retry, a pass over an inventory with nothing left, and for one call that takes every page of a second session, its listing thread waiting in the second snapshot for pages to be taken.
#[tokio::test]
async fn session_retirement_crosses_inventory_snapshots_and_stops_at_its_page_bound() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let mut window: Vec<Value> = (0..6u64)
        .flat_map(|index| {
            let mut assistant = opencode_assistant_with_tools(
                &format!("msg_a{index}"),
                1_700_000_001_000 + index * 2_000,
            );
            for part in assistant["parts"].as_array_mut().unwrap() {
                if let Some(call) = part["callID"].as_str().map(str::to_owned) {
                    part["callID"] = json!(format!("{call}_{index}"));
                }
            }
            [
                opencode_user(
                    &format!("msg_u{index}"),
                    1_700_000_000_000 + index * 2_000,
                    "please run the tests",
                ),
                assistant,
            ]
        })
        .collect();
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let captured = live_for_session(&store, SESSION).len();
    assert_eq!(captured, 24);
    let digest = kernel_routes::ProjectBinding::new(&project)
        .digest()
        .to_owned();
    let session = source_capture::CapturedSession {
        project_id: &digest,
        harness: "opencode",
        session_id: SESSION,
    };
    let one = NonZeroUsize::new(1).unwrap();
    assert!(!retire_pages(&store, session, one, 5).unwrap());
    assert_eq!(live_for_session(&store, SESSION).len(), captured - 5);
    // The last page's retirement is durable while its commit record is not written. A repeat finds nothing left and
    // confirms no deletion until the record is.
    assert!(!retire_pages(&store, session, one, captured - 6).unwrap());
    let last = live_for_session(&store, SESSION).pop().unwrap();
    consumers_have_passed(&store);
    store.fail_commit_record_writes_for_test(true);
    let mut artifacts = HashSet::new();
    let mut ran_ahead = 0;
    for left in ["one page", "none"] {
        let refused = source_capture::retire_session_pages(
            &store,
            session,
            one,
            usize::MAX,
            &mut artifacts,
            &mut || {
                ran_ahead += 1;
                Ok(())
            },
        );
        assert_eq!(refused, Err(kernel::KernelError::Io), "{left} left");
        assert!(live_for_session(&store, SESSION).is_empty());
    }
    assert_eq!(
        ran_ahead, 1,
        "a listing that fails ahead of a page runs nothing"
    );
    store.fail_commit_record_writes_for_test(false);
    assert!(object_of(dir.path(), &last).exists());
    source_capture::hand_over(&store, &artifacts);
    assert!(!object_of(dir.path(), &last).exists());
    let tip = store.tip().unwrap();
    assert!(retire_pages(&store, session, one, usize::MAX).unwrap());
    assert_eq!(store.tip().unwrap(), tip, "a retry commits nothing");

    let mut other = binding_with_harness(project.to_str().unwrap(), "opencode", "ses_other");
    other.config = capture_config(true);
    handler.bind_route(test_route(8), other);
    for message in &mut window {
        message["info"]["sessionID"] = json!("ses_other");
    }
    let mut request = transform_with(&window, "base-o");
    request["session_id"] = json!("ses_other");
    pass_on(&handler, test_route(8), request).await;
    settle(&handler).await;
    assert_eq!(live_for_session(&store, "ses_other").len(), captured);
    let (done, ended) = mpsc::channel();
    let of_other = Arc::clone(&store);
    std::thread::spawn(move || {
        let session = source_capture::CapturedSession {
            project_id: &digest,
            harness: "opencode",
            session_id: "ses_other",
        };
        done.send(retire_pages(&of_other, session, one, usize::MAX))
    });
    let ended = ended.recv_timeout(Duration::from_secs(60));
    assert_eq!(ended, Ok(Ok(true)), "the pages are taken to the end");
    assert!(live_for_session(&store, "ses_other").is_empty());
}

/// The live `repository_documents` descriptors of `path`, as `(revision, object id)`.
fn live_document(store: &KernelStore, path: &str) -> Vec<(String, String)> {
    live(store, OccurrenceClass::RepositoryDocuments)
        .into_iter()
        .filter(|row| identity_of(row)[2] == ("relative_path", path))
        .map(|row| (row.detail.revision.clone(), row.object_id))
        .collect()
}

/// One pass as the first of a new session of the project bound to route 7. A session's first pass composes its prompt block, which is where the pass reads the configured documents.
async fn document_pass(handler: &Handler, base: &str) -> Value {
    document_pass_with(handler, base, "hello").await
}

/// [`document_pass`] over a window of one user message holding `text`.
async fn document_pass_with(handler: &Handler, base: &str, text: &str) -> Value {
    let session = format!("ses-{base}");
    let mut bound = handler
        .bindings
        .lock()
        .expect("bindings mutex")
        .get(&test_route(7))
        .expect("route 7 is bound")
        .clone();
    bound.session = session.clone();
    let routes = handler
        .bindings
        .lock()
        .expect("bindings mutex")
        .values()
        .count();
    let route = test_route(100 + u16::try_from(routes).expect("few routes"));
    handler.bind_route(route, bound);
    let mut request = transform_with(&[opencode_user("msg_u1", 1_700_000_000_000, text)], base);
    request["session_id"] = json!(session);
    let response = pass_on(handler, route, request).await;
    settle(handler).await;
    response
}

/// `(invalidated_commit_seq, superseded_by)` of a descriptor row.
fn descriptor_state(project: &Path, object_id: &str) -> (Option<i64>, Option<String>) {
    rusqlite::Connection::open_with_flags(
        project
            .parent()
            .unwrap()
            .join("kernel")
            .join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .query_row(
        "SELECT invalidated_commit_seq,superseded_by FROM observations WHERE object_id=?1",
        [object_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

/// AC4 and AC17 (`sc-repodoc-one-live-revision-above-historical-head`, `sc-repodoc-raw-bytes-separate-from-prompt-hash`): a configured document read for the prompt is captured as one lineage keyed by path. Its first revision is 1. An unchanged file publishes nothing. An edit supersedes, and the earlier revision names its successor. A whitespace-only edit publishes a new revision of the raw bytes while the block in the prompt stays. A verified removal retires the lineage, and a recreated file republishes above the historical head. The descriptors admit as untrusted repository text, store `Sensitive`, and create no decision.
#[tokio::test]
async fn a_configured_document_is_one_lineage_whose_edits_supersede_and_removal_retires() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let doc = project.join("ARCHITECTURE.md");
    std::fs::write(&doc, "# Architecture\n\nOne daemon.\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let first = live_document(&store, "ARCHITECTURE.md");
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].0, "1");
    let row = live(&store, OccurrenceClass::RepositoryDocuments).remove(0);
    assert_eq!(
        bytes_of(&store, &row),
        "# Architecture\n\nOne daemon.\n",
        "raw bytes"
    );
    assert_eq!(row.sensitivity, kernel::Sensitivity::Sensitive);
    let decisions = store
        .slice_as_of(store.tip().unwrap())
        .unwrap()
        .decisions
        .len();

    // A pass that reuses its prompt block reads no documents, so an edit waits for the next compose read.
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "hello")],
            "base-s1",
        ),
    )
    .await;
    settle(&handler).await;
    std::fs::write(&doc, "# Architecture\n\nUncomposed.\n").unwrap();
    pass(
        &handler,
        transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "hello")],
            "base-s1",
        ),
    )
    .await;
    settle(&handler).await;
    assert_eq!(live_document(&store, "ARCHITECTURE.md"), first);
    std::fs::write(&doc, "# Architecture\n\nOne daemon.\n").unwrap();

    // Unchanged: nothing commits.
    let tip = capture_tip(&handler);
    document_pass(&handler, "base-2").await;
    assert_eq!(capture_tip(&handler), tip);
    assert_eq!(
        report(&handler)["documents_unchanged"],
        2,
        "route 7's composing first pass and this pass each found the file unchanged"
    );

    // An edit supersedes revision 1.
    std::fs::write(&doc, "# Architecture\n\nTwo daemons.\n").unwrap();
    document_pass(&handler, "base-3").await;
    let second = live_document(&store, "ARCHITECTURE.md");
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].0, "2");
    assert_eq!(
        descriptor_state(&project, &first[0].1).1.as_deref(),
        Some(second[0].1.as_str()),
        "a reference pinned to revision 1 reports its successor"
    );
    let scope = handler
        .bindings
        .lock()
        .expect("bindings mutex")
        .get(&test_route(7))
        .expect("route 7 is bound")
        .kernel_project
        .scope()
        .clone();
    let stale = store
        .guard_current_input(
            &kernel::CurrentInputExpectation {
                object_id: row.object_id.clone(),
                source_revision: 1,
                occurrence_id: row.detail.occurrence_id.clone(),
                payload_id: row.detail.payload_id.clone(),
                artifact_digest: row.detail.artifact_digest.clone(),
            },
            kernel::EligibilityBinding {
                project: &scope,
                destination: kernel::ArtifactDestination::Local,
            },
            Instant::now() + Duration::from_secs(5),
        )
        .unwrap()
        .expect_err("revision 1 is no longer current");
    assert_eq!(stale.reason(), &kernel::StaleInput::Superseded);
    drop(stale);

    // A whitespace-only edit: new raw bytes, the same block in the prompt.
    let block = crate::project_docs::read_project_docs_canonical(
        project.to_str().unwrap(),
        crate::project_docs::default_document_paths_for_test(),
    )
    .rendered_block;
    std::fs::write(&doc, "# Architecture  \n\nTwo daemons.\n\n").unwrap();
    assert_eq!(
        crate::project_docs::read_project_docs_canonical(
            project.to_str().unwrap(),
            crate::project_docs::default_document_paths_for_test(),
        )
        .rendered_block,
        block
    );
    document_pass(&handler, "base-4").await;
    assert_eq!(live_document(&store, "ARCHITECTURE.md")[0].0, "3");
    let third = live(&store, OccurrenceClass::RepositoryDocuments).remove(0);
    assert_eq!(
        bytes_of(&store, &third),
        "# Architecture  \n\nTwo daemons.\n\n",
        "the artifact holds the raw edited bytes"
    );

    // Removal retires; recreation republishes above the historical head.
    std::fs::remove_file(&doc).unwrap();
    document_pass(&handler, "base-5").await;
    assert!(live_document(&store, "ARCHITECTURE.md").is_empty());
    assert_eq!(report(&handler)["documents_retired"], 1);
    std::fs::write(&doc, "# Architecture\n\nBack.\n").unwrap();
    document_pass(&handler, "base-6").await;
    assert_eq!(live_document(&store, "ARCHITECTURE.md")[0].0, "4");
    // A second removal retires revision 4 under its own receipt, and a missing file with no live revision commits nothing.
    std::fs::remove_file(&doc).unwrap();
    document_pass(&handler, "base-7").await;
    assert!(live_document(&store, "ARCHITECTURE.md").is_empty());
    assert_eq!(report(&handler)["documents_retired"], 2);
    let tip = capture_tip(&handler);
    let missing = report(&handler)["documents_missing"].as_u64().unwrap();
    document_pass(&handler, "base-8").await;
    assert_eq!(capture_tip(&handler), tip);
    assert_eq!(
        report(&handler)["documents_missing"].as_u64().unwrap(),
        missing + 2
    );
    std::fs::write(&doc, "# Architecture\n\nBack.\n").unwrap();
    document_pass(&handler, "base-9").await;
    assert_eq!(live_document(&store, "ARCHITECTURE.md")[0].0, "5");

    let object_id = live_document(&store, "ARCHITECTURE.md")[0].1.clone();
    let admission: (String, String) = rusqlite::Connection::open_with_flags(
        project
            .parent()
            .unwrap()
            .join("kernel")
            .join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .query_row(
        "SELECT source_class,taint_class FROM admission_decisions WHERE subject_object_id=?1",
        [&object_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap();
    assert_eq!(
        admission,
        (
            SourceClass::UntrustedRepoText.as_str().to_owned(),
            TaintClass::RepoUntrustedText.as_str().to_owned()
        )
    );
    assert_eq!(
        store
            .slice_as_of(store.tip().unwrap())
            .unwrap()
            .decisions
            .len(),
        decisions,
        "document capture creates no decision"
    );
}

/// Leaves `store` with a commit that is durable and not recorded as acknowledged, and with a record that takes no write.
fn commit_unrecorded(store: &KernelStore) {
    store.fail_commit_record_writes_for_test(true);
    let intent = kernel::CommitIntent {
        producer: "source-capture-test".to_owned(),
        operation_key: "unrecorded".to_owned(),
        request_digest: "0".repeat(64),
        actor: "test".to_owned(),
        cause: "unrecorded".to_owned(),
    };
    let answer = store.commit(intent, |_| Ok(String::new())).map(drop);
    assert_eq!(answer, Err(kernel::KernelError::Io));
}

/// A repeat that finds a document retired rests on every commit up to its snapshot. While the newest is not recorded as acknowledged, it counts no document as missing.
#[tokio::test]
async fn a_retired_document_is_not_settled_before_its_commit_is_recorded() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let doc = project.join("ARCHITECTURE.md");
    std::fs::write(&doc, "# Architecture\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    std::fs::remove_file(&doc).unwrap();
    document_pass(&handler, "base-2").await;
    commit_unrecorded(&store);
    assert!(live_document(&store, "ARCHITECTURE.md").is_empty());
    let missing = count(&handler, "documents_missing");
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_missing"), missing);
    store.fail_commit_record_writes_for_test(false);
    document_pass(&handler, "base-4").await;
    assert_eq!(count(&handler, "documents_missing"), missing + 2);
}

/// A `repository_documents` lineage another domain owns is left alone: a missing local file at its path retires nothing and counts as missing, as the text path refuses to supersede a row the capture does not own.
#[tokio::test]
async fn a_missing_document_retires_only_the_captures_own_lineage() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    document_pass(&handler, "base-0").await;
    let store = kernel_store(&handler);
    publish_under_another_domain(&store, &project, &["ARCHITECTURE.md".to_owned()]);
    let foreign = live_document(&store, "ARCHITECTURE.md");
    assert_eq!(foreign.len(), 1);
    let missing = report(&handler)["documents_missing"].as_u64().unwrap();
    document_pass(&handler, "base-1").await;
    assert_eq!(
        live_document(&store, "ARCHITECTURE.md"),
        foreign,
        "another domain's lineage stays live"
    );
    assert_eq!(report(&handler)["documents_retired"], 0);
    assert_eq!(
        report(&handler)["documents_missing"].as_u64().unwrap(),
        missing + 2
    );
}

/// Publishes a `repository_documents` row of `project` at each of `paths` that another producer's domain owns. A pass of the project has ensured the project's scope.
fn publish_under_another_domain(store: &KernelStore, project: &Path, paths: &[String]) {
    publish_under(store, project, "other-producer", paths);
}

/// Publishes a document at each of `paths` of `project` under `domain`.
fn publish_under(store: &KernelStore, project: &Path, domain: &str, paths: &[String]) {
    let binding = kernel_routes::ProjectBinding::new(project);
    store
        .commit(
            kernel::CommitIntent {
                producer: "source-capture-test".to_owned(),
                operation_key: format!("domain-{domain}"),
                request_digest: "1".repeat(64),
                actor: "test".to_owned(),
                cause: "another producer's domain".to_owned(),
            },
            |envelope| {
                crate::kernel_routes::commit::ensure_domain(envelope, domain, &mut HashSet::new())?;
                Ok(String::new())
            },
        )
        .unwrap();
    let digest = binding.digest();
    let unit = |path: &String| crate::harness_sources::SourceUnit {
        class: OccurrenceClass::RepositoryDocuments,
        identity: vec![
            ("project_id", digest.to_owned()),
            ("repository_id", digest.to_owned()),
            ("relative_path", path.clone()),
        ],
        revision: "1".to_owned(),
        representation: crate::harness_sources::Representation::Text,
        text: "# Foreign\n".to_owned(),
        role: "document".to_owned(),
        not_typed: false,
        outcome: None,
    };
    let scope_id = binding.scope_id();
    let publisher = crate::harness_sources::SourcePublisher {
        kernel: store,
        domain_id: domain,
        scope_id: Some(&scope_id),
        egress: kernel::ProviderEgress::LocalOnly,
        sensitivity: kernel::Sensitivity::Sensitive,
    };
    for batch in paths.chunks(MAX_SOURCE_BATCH_UNITS) {
        let units: Vec<_> = batch.iter().map(unit).collect();
        crate::harness_sources::publish_screened(&publisher, &units, now_ms(), None).unwrap();
    }
}

/// A rename is a retirement at the old path and a publication at the new one, in one pass.
#[tokio::test]
async fn a_renamed_document_retires_the_old_path_and_publishes_the_new() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("STRUCTURE.md"), "# Layout\n").unwrap();
    document_pass(&handler, "base-1").await;
    std::fs::rename(
        project.join("STRUCTURE.md"),
        project.join("ARCHITECTURE.md"),
    )
    .unwrap();
    document_pass(&handler, "base-2").await;
    let store = kernel_store(&handler);
    assert!(live_document(&store, "STRUCTURE.md").is_empty());
    assert_eq!(live_document(&store, "ARCHITECTURE.md")[0].0, "1");
    assert_eq!(report(&handler)["documents_retired"], 1);
}

/// A refused window batch leaves the pass's documents to their own batch: a window whose unit conflicts still captures the edited document its pass composed.
#[tokio::test]
async fn a_refused_window_still_captures_its_documents() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let doc = project.join("ARCHITECTURE.md");
    std::fs::write(&doc, "# Architecture\n").unwrap();
    let window = |text: &str| [opencode_user("msg_u1", 1_700_000_000_000, text)];
    pass(&handler, transform_with(&window("original"), "base-1")).await;
    settle(&handler).await;
    std::fs::write(&doc, "# Architecture\n\nEdited.\n").unwrap();
    let mut request = transform_with(&window("edited in place"), "base-2");
    request["render_config"] = json!("recompose");
    pass(&handler, request).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_identity_conflict"], 1);
    let store = kernel_store(&handler);
    assert_eq!(live_document(&store, "ARCHITECTURE.md")[0].0, "2");
}

/// The text of a pass's documents is charged to the retained budget with its window, once as read and once as its unit.
#[tokio::test]
async fn a_documents_text_is_charged_with_its_window() {
    let retained = |document: Option<String>| async move {
        let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
        if let Some(document) = document {
            std::fs::write(project.join("ARCHITECTURE.md"), document).unwrap();
        }
        let (entered_tx, entered_rx) = mpsc::channel::<()>();
        let (go_tx, go_rx) = mpsc::channel::<()>();
        let go_rx = Arc::new(Mutex::new(go_rx));
        let entered_tx = Arc::new(Mutex::new(entered_tx));
        *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
            entered_tx.lock().unwrap().send(()).unwrap();
            go_rx.lock().unwrap().recv().unwrap();
        }));
        pass(
            &handler,
            transform_with(
                &[opencode_user("msg_u1", 1_700_000_000_000, "hello")],
                "base-1",
            ),
        )
        .await;
        tokio::task::spawn_blocking(move || entered_rx.recv().unwrap())
            .await
            .unwrap();
        let retained = report(&handler)["retained_bytes"].as_u64().unwrap();
        go_tx.send(()).unwrap();
        settle(&handler).await;
        retained
    };
    let without = retained(None).await;
    let with = retained(Some("x".repeat(60 * 1024))).await;
    assert!(with - without >= 2 * 60 * 1024, "{without} {with}");
}

/// AC17: the kernel store serves every project of the home, so a project's document is found among many projects' live documents. An unchanged file publishes nothing and a removal retires its own revision.
#[tokio::test]
async fn a_document_is_judged_against_its_own_project_among_many() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    for other in 0..10u16 {
        let root = dir.path().join(format!("other-{other}"));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("ARCHITECTURE.md"), format!("# Other {other}\n")).unwrap();
        let session = format!("ses-other-{other}");
        let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", &session);
        bound.config = capture_config(true);
        handler.bind_route(test_route(200 + other), bound);
        let mut request = transform_with(
            &[opencode_user("msg_u1", 1_700_000_000_000, "hello")],
            "base-o",
        );
        request["session_id"] = json!(session);
        pass_on(&handler, test_route(200 + other), request).await;
        settle(&handler).await;
    }
    let doc = project.join("ARCHITECTURE.md");
    std::fs::write(&doc, "# Architecture\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    assert_eq!(live(&store, OccurrenceClass::RepositoryDocuments).len(), 11);
    let tip = capture_tip(&handler);
    document_pass(&handler, "base-2").await;
    assert_eq!(
        capture_tip(&handler),
        tip,
        "an unchanged file publishes nothing"
    );
    assert_eq!(report(&handler)["documents_unchanged"], 1);
    std::fs::remove_file(&doc).unwrap();
    document_pass(&handler, "base-3").await;
    assert_eq!(report(&handler)["documents_retired"], 1);
    assert_eq!(live(&store, OccurrenceClass::RepositoryDocuments).len(), 10);
}

/// AC17 and F18 (`sc-repodoc-only-verified-missing-retires`): a symlink, a text past the 64 KiB unit cap, a file past the 256 KiB read cap, non-UTF-8 bytes, and a permission error are each counted and retire nothing; only a missing file retires.
#[tokio::test]
async fn unreadable_documents_are_counted_and_retire_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let doc = project.join("STRUCTURE.md");
    std::fs::write(&doc, "# Structure\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let live_before = live_document(&store, "STRUCTURE.md");
    assert_eq!(live_before.len(), 1);
    let elsewhere = dir.path().join("elsewhere.md");
    std::fs::write(&elsewhere, "linked").unwrap();
    type Arrange<'a> = Box<dyn Fn() + 'a>;
    let cases: Vec<(&str, Arrange<'_>)> = vec![
        (
            "documents_not_regular",
            Box::new(|| {
                std::fs::remove_file(&doc).unwrap();
                std::os::unix::fs::symlink(&elsewhere, &doc).unwrap();
            }),
        ),
        (
            "documents_oversize",
            Box::new(|| {
                std::fs::remove_file(&doc).unwrap();
                std::fs::write(&doc, "x".repeat(70 * 1024)).unwrap();
            }),
        ),
        (
            "documents_oversize",
            Box::new(|| {
                std::fs::write(&doc, "x".repeat(300 * 1024)).unwrap();
            }),
        ),
        (
            "documents_not_utf8",
            Box::new(|| {
                std::fs::write(&doc, [0xff, 0xfe, 0x00]).unwrap();
            }),
        ),
        (
            // Root reads a file of mode 0o000, so a root runner sees the text unchanged and the count stays.
            "documents_unreadable",
            Box::new(|| {
                std::fs::write(&doc, "# Structure\n").unwrap();
                std::fs::set_permissions(&doc, std::fs::Permissions::from_mode(0o000)).unwrap();
            }),
        ),
    ];
    let root = rustix::process::geteuid().is_root();
    for (round, (count, arrange)) in cases.iter().enumerate() {
        if root && *count == "documents_unreadable" {
            continue;
        }
        arrange();
        let before = report(&handler)[*count].as_u64().unwrap();
        document_pass(&handler, &format!("base-x{round}")).await;
        assert_eq!(
            report(&handler)[*count].as_u64().unwrap(),
            before + 1,
            "{count}"
        );
        assert_eq!(
            live_document(&store, "STRUCTURE.md"),
            live_before,
            "{count} retires nothing"
        );
    }
    std::fs::set_permissions(&doc, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(report(&handler)["documents_retired"], 0);
}

/// The response bytes are the same with capture on and off while a configured document is read for the prompt; a route that injects no documents captures none.
#[tokio::test]
async fn document_capture_leaves_the_response_and_respects_inject_docs() {
    let response = |enabled: bool, inject_docs: bool| async move {
        let mut config = capture_config(enabled);
        config.inject_docs = inject_docs;
        let (handler, dir, project) = capture_handler(config, true).await;
        std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
        let response = document_pass(&handler, "base-1").await;
        let captured = live_document(&kernel_store(&handler), "ARCHITECTURE.md").len();
        (response, captured, dir)
    };
    let (on, captured_on, _on_dir) = response(true, true).await;
    let (off, captured_off, _off_dir) = response(false, true).await;
    assert_eq!(on, off);
    assert_eq!((captured_on, captured_off), (1, 0));
    let (_, captured_without_docs, _dir) = response(true, false).await;
    assert_eq!(captured_without_docs, 0);
}

#[tokio::test]
async fn an_emergency_rerun_captures_the_documents_its_served_block_carries() {
    let mut config = default_test_config();
    config.source_capture_enabled = true;
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), config.clone()).await;
    rebind(&handler, &project, config);
    let doc = project.join("ARCHITECTURE.md");
    std::fs::write(&doc, "# Architecture\n").unwrap();
    let native: Vec<Value> = (1..=80u64)
        .map(|ordinal| {
            opencode_user(
                &format!("msg_{ordinal:03}"),
                1_700_000_000_000 + ordinal,
                &format!("message {ordinal} {}", "word ".repeat(800)),
            )
        })
        .collect();
    pass(&handler, transform_with(&native, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    assert_eq!(live_document(&store, "ARCHITECTURE.md")[0].0, "1");

    std::fs::write(&doc, "# Architecture\n\nEdited.\n").unwrap();
    let mut request = transform_with(&native, "base-2");
    request["usage"] = json!(ModuleUsage {
        current_total_input_tokens: 48_000,
        context_limit_tokens: 50_000,
        ..ModuleUsage::default()
    });
    let response = pass(&handler, request).await;
    settle(&handler).await;
    assert_eq!(response["history_summarizer"]["fired"], true);
    assert_eq!(response["action"], "SOFT");
    assert!(response.to_string().contains("Edited."));
    let current = live_document(&store, "ARCHITECTURE.md");
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].0, "2", "{}", report(&handler));
    let row = live(&store, OccurrenceClass::RepositoryDocuments)
        .into_iter()
        .find(|row| row.object_id == current[0].1)
        .expect("a live descriptor");
    assert_eq!(bytes_of(&store, &row), "# Architecture\n\nEdited.\n");
}

fn count(handler: &Handler, name: &str) -> u64 {
    report(handler)[name].as_u64().unwrap()
}

/// Deletes the artifact stored under `digest`; a purge names its operator, target, and reason, and `fault` stops a purge after its commit, before the unlink, leaving a pending unlink.
fn delete_artifact(
    store: &KernelStore,
    digest: &str,
    kind: kernel::ArtifactDeletionKind,
    fault: Option<kernel::ArtifactDeletionFault>,
) {
    let purge = kind == kernel::ArtifactDeletionKind::Purge;
    let request = kernel::ArtifactDeletionRequest {
        intent: kernel::CommitIntent {
            producer: "capture-test".to_owned(),
            operation_key: format!("delete:{digest}:{kind:?}"),
            request_digest: digest.to_owned(),
            actor: "test".to_owned(),
            cause: "readmission".to_owned(),
        },
        identity: kernel::ArtifactDeletionIdentity::Digest(digest.to_owned()),
        kind,
        operator_id: purge.then(|| "operator".to_owned()),
        target_locator: purge.then(|| "incident://readmission".to_owned()),
        reason: purge.then(|| "readmission".to_owned()),
        deleted_at: now_ms(),
    };
    match fault {
        None => {
            store.delete_artifact(request).unwrap();
        }
        Some(fault) => {
            let error = store
                .delete_artifact_with_fault_for_test(request, fault)
                .unwrap_err();
            assert_eq!(error.kind(), kernel::ArtifactErrorKind::PurgeUnlinkPending);
        }
    }
}

/// Publishes `text` as one unit and returns the payload digest its descriptor cites, after checking that the pre-screen's digest of the same bytes is that digest.
async fn published_digest(handler: &Handler, project: &Path, text: &str) -> String {
    let window = [opencode_user("msg_a", 1_700_000_000_000, text)];
    let end = capture_job(handler, project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::Completed);
    let rows = live(&kernel_store(handler), OccurrenceClass::Messages);
    assert_eq!(rows.len(), 1);
    let digest = kernel::source_identity::payload_id(text.as_bytes());
    assert_eq!(rows[0].detail.artifact_digest, digest);
    digest
}

/// The purged unit's bytes under a new identity, beside a sibling.
fn readmission_window(text: &str) -> [Value; 2] {
    [
        opencode_user("msg_again", 1_700_000_000_001, text),
        opencode_user("msg_sibling", 1_700_000_000_002, "a sibling"),
    ]
}

/// AE5: a unit whose bytes a purge tombstone or a pending unlink names is refused alone before the commit, its sibling publishes in the same pass, and the next pass answers both from the memo.
#[tokio::test]
async fn a_blocked_digest_is_refused_alone_and_its_sibling_publishes() {
    for fault in [None, Some(kernel::ArtifactDeletionFault::AfterCommit)] {
        let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
        let digest = published_digest(&handler, &project, "purged bytes").await;
        let store = kernel_store(&handler);
        delete_artifact(&store, &digest, kernel::ArtifactDeletionKind::Purge, fault);
        let (published, terminal, errors) = (
            count(&handler, "units_published"),
            count(&handler, "units_refused_terminal"),
            count(&handler, "kernel_error"),
        );
        let window = readmission_window("purged bytes");
        let end = capture_job(&handler, &project, SESSION, &window).await;
        assert_eq!(end, source_capture::Count::Completed, "{fault:?}");
        assert_eq!(
            count(&handler, "units_published") - published,
            1,
            "{fault:?}"
        );
        assert_eq!(
            count(&handler, "units_refused_terminal") - terminal,
            1,
            "{fault:?}"
        );
        assert_eq!(count(&handler, "kernel_error") - errors, 0, "{fault:?}");

        let skipped = count(&handler, "units_memo_skipped");
        let tip = store.tip().unwrap();
        let end = capture_job(&handler, &project, SESSION, &window).await;
        assert_eq!(end, source_capture::Count::Completed, "{fault:?}");
        assert_eq!(
            count(&handler, "units_memo_skipped") - skipped,
            2,
            "{fault:?}"
        );
        assert_eq!(store.tip().unwrap(), tip, "{fault:?}");
        let texts: Vec<String> = live(&store, OccurrenceClass::Messages)
            .iter()
            .map(|row| identity_of(row)[3].1.to_owned())
            .collect();
        assert!(texts.contains(&"msg_sibling".to_owned()), "{fault:?}");
        assert!(!texts.contains(&"msg_again".to_owned()), "{fault:?}");
    }
}

/// A purge that commits after screening and before the batch commit fails that one pass with the unnamed conflict; the next pass screens the unit out and publishes its sibling.
#[tokio::test]
async fn a_purge_between_screen_and_commit_fails_one_pass_then_converges() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let digest = published_digest(&handler, &project, "raced bytes").await;
    let store = kernel_store(&handler);
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    *handler
        .source_capture
        .between_screen_and_commit
        .lock()
        .unwrap() = Some(Arc::new({
        let store = Arc::clone(&store);
        let fired = Arc::clone(&fired);
        move || {
            if !fired.swap(true, std::sync::atomic::Ordering::SeqCst) {
                delete_artifact(&store, &digest, kernel::ArtifactDeletionKind::Purge, None);
            }
        }
    }));
    let window = readmission_window("raced bytes");
    let (published, terminal, errors) = (
        count(&handler, "units_published"),
        count(&handler, "units_refused_terminal"),
        count(&handler, "kernel_error"),
    );
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::KernelError);
    assert!(fired.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(count(&handler, "kernel_error") - errors, 1);
    assert_eq!(count(&handler, "units_published"), published);

    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::Completed);
    assert_eq!(count(&handler, "kernel_error") - errors, 1);
    assert_eq!(count(&handler, "units_published") - published, 1);
    assert_eq!(count(&handler, "units_refused_terminal") - terminal, 1);

    let skipped = count(&handler, "units_memo_skipped");
    let tip = store.tip().unwrap();
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::Completed);
    assert_eq!(count(&handler, "units_memo_skipped") - skipped, 2);
    assert_eq!(store.tip().unwrap(), tip);
}

/// A unit whose descriptor receipt is stored replays it after its bytes are purged, with the memo empty as after a restart; the same bytes under a new identity are refused.
#[tokio::test]
async fn a_purged_unit_with_a_stored_receipt_replays() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let digest = published_digest(&handler, &project, "replayed bytes").await;
    let store = kernel_store(&handler);
    delete_artifact(&store, &digest, kernel::ArtifactDeletionKind::Purge, None);
    handler.source_capture.forget_memo_for_test();
    let (replayed, terminal) = (
        count(&handler, "units_replayed"),
        count(&handler, "units_refused_terminal"),
    );
    let window = [opencode_user("msg_a", 1_700_000_000_000, "replayed bytes")];
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::Completed);
    assert_eq!(count(&handler, "units_replayed") - replayed, 1);
    assert_eq!(count(&handler, "units_refused_terminal"), terminal);

    let window = [opencode_user("msg_b", 1_700_000_000_001, "replayed bytes")];
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::Completed);
    assert_eq!(count(&handler, "units_refused_terminal") - terminal, 1);
}

/// A digest whose only state is a reclaiming reservation is not refused terminally: ingest refuses the batch retryably, the units stay pending, and they publish once reclamation finishes. A descriptor-cited digest is kept for replay, so the reclaimed bytes are stored as plain evidence.
#[tokio::test]
async fn a_reclaiming_digest_stays_pending_and_publishes_after_reclamation() {
    const DAY_MS: i64 = 24 * 60 * 60 * 1_000;
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    published_digest(&handler, &project, "an earlier unit").await;
    let store = kernel_store(&handler);
    let digest = store
        .ingest_artifact(kernel::ArtifactIngestRequest {
            intent: kernel::CommitIntent {
                producer: "capture-test".to_owned(),
                operation_key: "plain-evidence".to_owned(),
                request_digest: kernel::source_identity::payload_id(b"plain-evidence"),
                actor: "test".to_owned(),
                cause: "readmission".to_owned(),
            },
            payload: b"reclaimed bytes".to_vec(),
            evidence_id: "evidence-plain".to_owned(),
            object_id: "object-plain".to_owned(),
            object_kind: "evidence".to_owned(),
            domain_id: "harness-capture".to_owned(),
            source_kind: "repository".to_owned(),
            source_id: "src/plain".to_owned(),
            source_revision: 1,
            media_type: "text/plain".to_owned(),
            retention_class: "canonical".to_owned(),
            retain_until: None,
            asserted_sensitivity: kernel::Sensitivity::Normal,
            provider_egress: kernel::ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap()
        .digest;
    assert_eq!(
        digest,
        kernel::source_identity::payload_id(b"reclaimed bytes")
    );
    delete_artifact(&store, &digest, kernel::ArtifactDeletionKind::Delete, None);
    let after_grace = now_ms() + 16 * DAY_MS;
    assert!(
        store
            .run_staging_maintenance_with_fault_for_test(
                after_grace,
                kernel::ArtifactGcFault::AfterReclaiming,
            )
            .is_err()
    );
    let (_, blocked) = store
        .preview(Instant::now() + Duration::from_secs(5), |preview| {
            preview.artifact_readmission_blocked(&digest)
        })
        .unwrap();
    assert!(!blocked);
    let (published, terminal) = (
        count(&handler, "units_published"),
        count(&handler, "units_refused_terminal"),
    );
    let window = readmission_window("reclaimed bytes");
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::KernelError);
    assert_eq!(count(&handler, "units_published"), published);
    assert_eq!(count(&handler, "units_refused_terminal"), terminal);

    store.run_staging_maintenance(after_grace).unwrap();
    let end = capture_job(&handler, &project, SESSION, &window).await;
    assert_eq!(end, source_capture::Count::Completed);
    assert_eq!(count(&handler, "units_published") - published, 2);
    assert_eq!(count(&handler, "units_refused_terminal"), terminal);
}

/// Commits every file of `root` as a new repository's only commit and returns `git:` and its id.
fn commit_repository(root: &Path) -> String {
    use super::source_corpus::git;
    git(root, &["init", "-q", "-b", "main"]).unwrap();
    git(root, &["add", "-A"]).unwrap();
    git(root, &["commit", "-q", "-m", "documents"]).unwrap();
    format!("git:{}", git(root, &["rev-parse", "HEAD"]).unwrap().trim())
}

/// One document pass at `root` on `route`, as the first pass of a new session there.
async fn document_pass_at(handler: &Handler, root: &Path, route: u16, base: &str) {
    let session = format!("ses-{route}-{base}");
    let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", &session);
    bound.config = capture_config(true);
    handler.bind_route(test_route(route), bound);
    let mut request = transform_with(&[opencode_user("msg_u1", 1_700_000_000_000, "hello")], base);
    request["session_id"] = json!(session);
    pass_on(handler, test_route(route), request).await;
    settle(handler).await;
}

/// The `(repository_id, revision)` of every live capture of `path`.
fn document_identities(store: &KernelStore, path: &str) -> Vec<(String, String)> {
    live(store, OccurrenceClass::RepositoryDocuments)
        .into_iter()
        .filter(|row| identity_of(row)[2] == ("relative_path", path))
        .map(|row| {
            (
                identity_of(&row)[1].1.to_owned(),
                row.detail.revision.clone(),
            )
        })
        .collect()
}

/// AE2 and `ri-memo-fixed-for-incarnation-and-restart-converges`: a document captured while the project was no repository keeps that identity for the incarnation; after a restart the derived identity retires the legacy row and publishes one row under `git:R`. The adapter refuses each pass's window message, whose session differs from the pass's, so the document is the only publication.
#[tokio::test]
async fn a_legacy_document_row_moves_to_the_derived_repository_identity_after_restart() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let project_id = identity_of(&live(&store, OccurrenceClass::RepositoryDocuments)[0])[0]
        .1
        .to_owned();
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(project_id.clone(), "1".to_owned())]
    );
    let repository = commit_repository(&project);

    let retired = count(&handler, "documents_retired");
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "documents_retired"), retired);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(project_id.clone(), "1".to_owned())]
    );

    handler.source_capture.forget_memo_for_test();
    let published = count(&handler, "units_published");
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_retired") - retired, 1);
    assert_eq!(count(&handler, "units_published") - published, 1);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository.clone(), "1".to_owned())]
    );

    handler.source_capture.forget_memo_for_test();
    let unchanged = count(&handler, "documents_unchanged");
    document_pass(&handler, "base-4").await;
    assert_eq!(count(&handler, "documents_retired") - retired, 1);
    assert_eq!(count(&handler, "documents_unchanged") - unchanged, 1);
}

/// `ri-stale-identity-row-retired-before-new-revision`: a crash after the stale row retires and before the new lineage publishes leaves the path with no live row; the next pass publishes the new lineage's first revision and retires nothing.
#[tokio::test]
async fn a_crash_between_retire_and_publish_leaves_no_live_row_and_the_next_pass_publishes() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let repository = commit_repository(&project);
    handler.source_capture.forget_memo_for_test();
    *handler
        .source_capture
        .between_document_retire_and_publish
        .lock()
        .unwrap() = Some(Arc::new(|| {
        panic!("injected crash between retire and publish")
    }));
    document_pass(&handler, "base-2").await;
    settle_panicked(&handler, || count(&handler, "worker_panicked") == 1).await;
    assert_eq!(document_identities(&store, "ARCHITECTURE.md"), []);

    *handler
        .source_capture
        .between_document_retire_and_publish
        .lock()
        .unwrap() = None;
    let retired = count(&handler, "documents_retired");
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_retired"), retired);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository, "1".to_owned())]
    );
}

/// AE3: two worktrees of one repository bind two projects that share one repository identity, so each holds its own lineage and alternating passes commit nothing.
#[tokio::test]
async fn two_worktrees_share_a_repository_identity_and_keep_their_lineages() {
    use super::source_corpus::git;
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    let repository = commit_repository(&project);
    let worktree = dir.path().join("worktree");
    git(
        &project,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "side",
            worktree.to_str().unwrap(),
        ],
    )
    .unwrap();
    document_pass_at(&handler, &project, 300, "base-1").await;
    document_pass_at(&handler, &worktree, 301, "base-1").await;
    let store = kernel_store(&handler);
    let rows: Vec<LiveDescriptor> = live(&store, OccurrenceClass::RepositoryDocuments);
    assert_eq!(rows.len(), 2);
    assert_ne!(identity_of(&rows[0])[0], identity_of(&rows[1])[0]);
    for row in &rows {
        assert_eq!(identity_of(row)[1], ("repository_id", repository.as_str()));
    }
    let tip = capture_tip(&handler);
    let retired = count(&handler, "documents_retired");
    for base in ["base-2", "base-3"] {
        document_pass_at(&handler, &project, 300, base).await;
        document_pass_at(&handler, &worktree, 301, base).await;
    }
    assert_eq!(count(&handler, "documents_retired"), retired);
    let revisions: Vec<(String, String)> = live(&store, OccurrenceClass::RepositoryDocuments)
        .iter()
        .map(|row| (row.object_id.clone(), row.detail.revision.clone()))
        .collect();
    assert_eq!(
        revisions,
        rows.iter()
            .map(|row| (row.object_id.clone(), row.detail.revision.clone()))
            .collect::<Vec<_>>()
    );
    assert_eq!(capture_tip(&handler), tip);
}

/// `ri-failed-derivation-refuses-pass-and-memoizes-nothing`: a derivation that cannot read an object or outlasts its share of the job's budget refuses both of the pass's document reads, retires and publishes no document, and memoizes nothing, so the next pass derives and publishes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_derivation_refuses_the_documents_and_the_next_pass_derives() {
    use super::source_corpus::git;
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    let repository = commit_repository(&project);
    let root = repository.strip_prefix("git:").unwrap();
    let object = project
        .join(".git/objects")
        .join(&root[..2])
        .join(&root[2..]);
    let saved = std::fs::read(&object).unwrap();
    std::fs::remove_file(&object).unwrap();
    let store = kernel_store(&handler);
    let refused = count(&handler, "documents_refused");
    document_pass(&handler, "base-1").await;
    assert_eq!(count(&handler, "documents_refused") - refused, 2);
    assert_eq!(document_identities(&store, "ARCHITECTURE.md"), []);
    std::fs::write(&object, saved).unwrap();
    assert!(git(&project, &["cat-file", "-e", root]).is_ok());

    *handler
        .source_capture
        .before_repository_derivation
        .lock()
        .unwrap() = Some(Arc::new(|| {
        std::thread::sleep(source_capture::REPOSITORY_WALK_BUDGET + Duration::from_millis(100));
    }));
    // The route's first pass of its own session composes the block, so it reads the documents, and its window message publishes in the window's commit after the walk's share of the budget ran out.
    let (deadlines, published) = (
        count(&handler, "deadline"),
        count(&handler, "units_published"),
    );
    pass(
        &handler,
        transform_with(
            &[opencode_user(
                "msg_window",
                1_700_000_000_000,
                "window text",
            )],
            "base-2",
        ),
    )
    .await;
    for _ in 0..1_000 {
        if handler.source_capture.is_idle() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(count(&handler, "deadline") - deadlines, 1);
    assert_eq!(count(&handler, "documents_refused") - refused, 4);
    assert_eq!(
        count(&handler, "units_published") - published,
        1,
        "{}",
        report(&handler)
    );
    assert_eq!(document_identities(&store, "ARCHITECTURE.md"), []);

    *handler
        .source_capture
        .before_repository_derivation
        .lock()
        .unwrap() = None;
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_refused") - refused, 4);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository, "1".to_owned())]
    );
}

/// A shallow checkout falls back to the project on every pass; unshallowing it moves the document at the next incarnation, retiring the fallback row once.
#[tokio::test]
async fn a_shallow_checkout_falls_back_until_a_restart_after_unshallowing() {
    use super::source_corpus::git;
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let source = dir.path().join("source");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(source.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    let repository = commit_repository(&source);
    std::fs::write(source.join("ARCHITECTURE.md"), "# Architecture\n\nTwo.\n").unwrap();
    git(&source, &["commit", "-q", "-am", "second"]).unwrap();
    let url = format!("file://{}", source.display());
    git(&project, &["init", "-q", "-b", "main"]).unwrap();
    git(&project, &["fetch", "-q", "--depth", "1", &url, "main"]).unwrap();
    git(&project, &["checkout", "-q", "FETCH_HEAD"]).unwrap();
    let store = kernel_store(&handler);
    document_pass(&handler, "base-1").await;
    let fallback = document_identities(&store, "ARCHITECTURE.md");
    assert_eq!(fallback.len(), 1);
    assert_ne!(fallback[0].0, repository);
    handler.source_capture.forget_memo_for_test();
    document_pass(&handler, "base-2").await;
    assert_eq!(document_identities(&store, "ARCHITECTURE.md"), fallback);

    git(&project, &["fetch", "-q", "--unshallow", &url, "main"]).unwrap();
    let retired = count(&handler, "documents_retired");
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_retired"), retired);
    assert_eq!(document_identities(&store, "ARCHITECTURE.md"), fallback);

    handler.source_capture.forget_memo_for_test();
    document_pass(&handler, "base-4").await;
    assert_eq!(count(&handler, "documents_retired") - retired, 1);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository, "1".to_owned())]
    );
}

/// `ri-stale-identity-row-retired-before-new-revision`, the general case: a path holding live rows under two other repository identities retires both, each in its own commit, before its current lineage publishes.
#[tokio::test]
async fn every_stale_lineage_of_a_path_retires_before_the_current_one_publishes() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let project_id = identity_of(&live(&store, OccurrenceClass::RepositoryDocuments)[0])[0]
        .1
        .to_owned();
    let scope_id = format!("project:{project_id}");
    let publisher = crate::harness_sources::SourcePublisher {
        kernel: &store,
        domain_id: "harness-capture",
        scope_id: Some(&scope_id),
        egress: kernel::ProviderEgress::LocalOnly,
        sensitivity: kernel::Sensitivity::Sensitive,
    };
    let unit = crate::harness_sources::SourceUnit {
        class: OccurrenceClass::RepositoryDocuments,
        identity: vec![
            ("project_id", project_id.clone()),
            ("repository_id", "git:an-earlier-root".to_owned()),
            ("relative_path", "ARCHITECTURE.md".to_owned()),
        ],
        revision: "1".to_owned(),
        representation: crate::harness_sources::Representation::Text,
        text: "# Architecture\n".to_owned(),
        role: "document".to_owned(),
        not_typed: false,
        outcome: None,
    };
    let published =
        crate::harness_sources::publish_screened(&publisher, &[unit], now_ms(), None).unwrap();
    assert!(matches!(
        published[0],
        crate::harness_sources::UnitDisposition::Published(_)
    ));
    assert_eq!(document_identities(&store, "ARCHITECTURE.md").len(), 2);
    let repository = commit_repository(&project);
    handler.source_capture.forget_memo_for_test();
    let retired = count(&handler, "documents_retired");
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "documents_retired") - retired, 2);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository, "1".to_owned())]
    );
}

fn docs_config(paths: &[&str]) -> DaemonConfig {
    let mut config = capture_config(true);
    config.project_doc_files = crate::project_docs::admit_document_paths(paths).unwrap();
    config
}

/// A configured list of three present files, one changed, publishes one revision and counts two unchanged, each row under its configured path; a path that leaves the list is not read, and its row is retired and counted.
#[tokio::test]
async fn a_configured_document_list_captures_each_entry_under_its_configured_path() {
    let paths = ["docs/ARCHITECTURE.md", "notes/design/plan.md", "README.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    rebind(&handler, &project, docs_config(&paths));
    for path in paths {
        let file = project.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, format!("# {path}\n")).unwrap();
    }
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    assert_eq!(
        captured_paths(&store),
        ["README.md", "docs/ARCHITECTURE.md", "notes/design/plan.md"]
    );

    std::fs::write(project.join("README.md"), "# README\n\nChanged.\n").unwrap();
    let (published, unchanged) = (
        count(&handler, "units_published"),
        count(&handler, "documents_unchanged"),
    );
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "units_published") - published, 1);
    assert_eq!(count(&handler, "documents_unchanged") - unchanged, 2);
    assert_eq!(
        document_identities(&store, "README.md")
            .into_iter()
            .map(|(_, revision)| revision)
            .collect::<Vec<_>>(),
        ["2"]
    );

    rebind(&handler, &project, docs_config(&paths[..2]));
    let (retired, unchanged) = (
        count(&handler, "documents_retired"),
        count(&handler, "documents_unchanged"),
    );
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_retired") - retired, 1);
    assert_eq!(count(&handler, "documents_unchanged") - unchanged, 2);
    assert_eq!(document_identities(&store, "README.md"), []);
}

/// The path of every live captured document, sorted.
fn captured_paths(store: &KernelStore) -> Vec<String> {
    let rows = live(store, OccurrenceClass::RepositoryDocuments);
    let mut paths: Vec<String> = rows
        .iter()
        .map(|row| identity_of(row)[2].1.to_owned())
        .collect();
    paths.sort_unstable();
    paths
}

/// The live captured document at `path`.
fn captured_document(store: &KernelStore, path: &str) -> LiveDescriptor {
    live(store, OccurrenceClass::RepositoryDocuments)
        .into_iter()
        .find(|row| identity_of(row)[2] == ("relative_path", path))
        .expect("a live captured document")
}

/// A path taken off `project_docs.files` ends at the next composition, its row and its evidence in one commit, with the file still in place; the listed document stays, and a further composition commits nothing. It rejects a pass that visits its listed paths alone, and an end that leaves the evidence.
#[tokio::test]
async fn a_document_taken_off_the_list_retires_with_its_evidence() {
    let paths = ["ARCHITECTURE.md", "docs/GUIDE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    std::fs::create_dir_all(project.join("docs")).unwrap();
    std::fs::write(project.join("ARCHITECTURE.md"), "# kept\n").unwrap();
    std::fs::write(project.join("docs/GUIDE.md"), "# taken off the list\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let kept = captured_document(&store, "ARCHITECTURE.md");
    let guide = captured_document(&store, "docs/GUIDE.md");
    let both = [kept.clone(), guide];
    assert_eq!(evidence_is_live(&store, &both), [true, true]);

    rebind(&handler, &project, docs_config(&paths[..1]));
    let (tip, retired) = (capture_tip(&handler), count(&handler, "documents_retired"));
    document_pass(&handler, "base-2").await;
    assert_eq!(captured_paths(&store), paths[..1]);
    assert_eq!(evidence_is_live(&store, &both), [true, false]);
    assert_eq!(count(&handler, "documents_retired") - retired, 1);
    assert_eq!(capture_tip(&handler), tip + 1);
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_retired") - retired, 1);
    assert_eq!(capture_tip(&handler), tip + 1);
}

/// `"project_docs": { "files": [] }` ends every captured document of the project at the next composition. A composition with an empty list and nothing captured commits nothing. It rejects a sweep that needs a listed path to run.
#[tokio::test]
async fn an_emptied_list_retires_every_captured_document() {
    let paths = ["ARCHITECTURE.md", "STRUCTURE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&[]), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# one\n").unwrap();
    std::fs::write(project.join("STRUCTURE.md"), "# two\n").unwrap();
    let store = kernel_store(&handler);
    let tip = capture_tip(&handler);
    document_pass(&handler, "base-0").await;
    assert_eq!(capture_tip(&handler), tip);

    rebind(&handler, &project, docs_config(&paths));
    document_pass(&handler, "base-1").await;
    let captured = live(&store, OccurrenceClass::RepositoryDocuments);
    assert_eq!(evidence_is_live(&store, &captured), [true, true]);

    rebind(&handler, &project, docs_config(&[]));
    document_pass(&handler, "base-2").await;
    assert_eq!(captured_paths(&store), [""; 0]);
    assert_eq!(evidence_is_live(&store, &captured), [false, false]);

    // A composition that finds nothing left rests on the retirements before it, so it completes once their commits are recorded as acknowledged.
    commit_unrecorded(&store);
    let completed = count(&handler, "completed");
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "completed"), completed);
    store.fail_commit_record_writes_for_test(false);
    document_pass(&handler, "base-4").await;
    assert_eq!(count(&handler, "completed") - completed, 1);
}

/// A deleted file at a listed path ends the evidence with the row, in one commit. It rejects an end of the row alone.
#[tokio::test]
async fn a_missing_documents_evidence_retires_with_its_row() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let doc = project.join("STRUCTURE.md");
    std::fs::write(&doc, "# deleted later\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let captured = [captured_document(&store, "STRUCTURE.md")];
    assert_eq!(evidence_is_live(&store, &captured), [true]);
    std::fs::remove_file(&doc).unwrap();
    let tip = capture_tip(&handler);
    document_pass(&handler, "base-2").await;
    assert_eq!(captured_paths(&store), [""; 0]);
    assert_eq!(evidence_is_live(&store, &captured), [false]);
    assert_eq!(capture_tip(&handler), tip + 1);
}

/// The replaced text of each edited document ends in the commit that publishes the newer one, and a further composition commits nothing. A publication whose commit is durable and unacknowledged ends it too, though the next composition finds the text unchanged. It rejects a publication that leaves the replaced revision's evidence, one that ends the first document's alone, and an end in a second commit.
#[tokio::test]
async fn an_edited_documents_replaced_evidence_retires() {
    let paths = ["ARCHITECTURE.md", "STRUCTURE.md"];
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let write = |text: &str| {
        for path in paths {
            std::fs::write(project.join(path), format!("# {path} {text}\n")).unwrap();
        }
    };
    write("first");
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let rows = || paths.map(|path| captured_document(&store, path));
    let first = rows();
    write("second");
    let tip = capture_tip(&handler);
    document_pass(&handler, "base-2").await;
    let second = rows();
    assert_eq!(bytes_of(&store, &second[1]), "# STRUCTURE.md second\n");
    assert_eq!(evidence_is_live(&store, &first), [false, false]);
    assert_eq!(evidence_is_live(&store, &second), [true, true]);
    assert_eq!(capture_tip(&handler), tip + 1);
    document_pass(&handler, "base-3").await;
    assert_eq!(capture_tip(&handler), tip + 1);

    write("third");
    let failing = Arc::clone(&store);
    let hook = &handler.source_capture.between_document_retire_and_publish;
    *hook.lock().unwrap() = Some(Arc::new(move || {
        failing.fail_commit_record_writes_for_test(true);
    }));
    let refused = count(&handler, "documents_refused");
    document_pass(&handler, "base-4").await;
    assert_eq!(count(&handler, "documents_refused") - refused, 2);
    *hook.lock().unwrap() = None;
    store.fail_commit_record_writes_for_test(false);
    assert_eq!(bytes_of(&store, &rows()[1]), "# STRUCTURE.md third\n");
    let unchanged = count(&handler, "documents_unchanged");
    document_pass(&handler, "base-5").await;
    assert_eq!(count(&handler, "documents_unchanged") - unchanged, 2);
    assert_eq!(evidence_is_live(&store, &second), [false, false]);
    assert_eq!(evidence_is_live(&store, &rows()), [true, true]);
}

/// A text in which capture recognizes a secret is not stored: a document whose first text holds one is never kept, and one whose newer text holds one keeps its last copy, also where the project's repository identity changes with it. Once the newer text can be stored, the earlier identity's copy ends. It rejects an end of the earlier copy ahead of the check of the text that replaces it.
#[tokio::test]
async fn a_refused_newer_text_leaves_the_last_copy() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let doc = project.join("ARCHITECTURE.md");
    std::fs::write(&doc, "# last copy\n").unwrap();
    let with_a_secret = format!("# newer\n\n{CITED_SECRET}\n");
    std::fs::write(project.join("STRUCTURE.md"), &with_a_secret).unwrap();
    let refused = count(&handler, "documents_refused");
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    assert_eq!(count(&handler, "documents_refused") - refused, 1);
    assert_eq!(captured_paths(&store), ["ARCHITECTURE.md"]);
    let last = captured_document(&store, "ARCHITECTURE.md");
    std::fs::write(&doc, &with_a_secret).unwrap();
    let tip = capture_tip(&handler);
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "documents_refused") - refused, 3);
    assert_eq!(capture_tip(&handler), tip);
    assert_eq!(
        evidence_is_live(&store, std::slice::from_ref(&last)),
        [true]
    );
    assert_eq!(captured_paths(&store), ["ARCHITECTURE.md"]);

    let repository = commit_repository(&project);
    handler.source_capture.forget_memo_for_test();
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_refused") - refused, 5);
    assert_eq!(count(&handler, "documents_retired"), 0);
    assert_eq!(captured_document(&store, "ARCHITECTURE.md"), last);
    assert_eq!(
        evidence_is_live(&store, std::slice::from_ref(&last)),
        [true]
    );
    std::fs::write(&doc, "# newer\n").unwrap();
    document_pass(&handler, "base-4").await;
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository, "1".to_owned())]
    );
    assert_eq!(evidence_is_live(&store, &[last]), [false]);
    assert_eq!(count(&handler, "documents_retired"), 1);
}

/// A row that ends because the project's repository identity changed takes its evidence along, at a listed path and at one that left the list with it, while the row that the new identity publishes of the same text keeps its own.
#[tokio::test]
async fn a_changed_repository_identity_retires_the_earlier_rows_evidence() {
    let paths = ["ARCHITECTURE.md", "UNLISTED.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# same text\n").unwrap();
    std::fs::write(project.join("UNLISTED.md"), "# unlisted\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let [earlier, unlisted] = paths.map(|path| captured_document(&store, path));
    commit_repository(&project);
    handler.source_capture.forget_memo_for_test();
    rebind(&handler, &project, docs_config(&paths[..1]));
    document_pass(&handler, "base-2").await;
    let current = captured_document(&store, "ARCHITECTURE.md");
    assert_ne!(current.object_id, earlier.object_id);
    assert_eq!(captured_paths(&store), paths[..1]);
    assert_eq!(
        evidence_is_live(&store, &[earlier, unlisted, current]),
        [false, false, true]
    );
}

/// Where the sweep itself fails, nothing ends and the listed read counts as refused. The list's end needs no repository identity: a row of an earlier identity ends at a path off the list in a pass whose derivation fails, which leaves the listed row as it is. It rejects a failed sweep that counts no read, a sweep behind the derivation and a sweep of the current identity's rows alone.
#[tokio::test]
async fn a_failed_derivation_still_ends_a_document_off_the_list() {
    let paths = ["ARCHITECTURE.md", "UNLISTED.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    for path in paths {
        std::fs::write(project.join(path), format!("# {path}\n")).unwrap();
    }
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let rows = paths.map(|path| captured_document(&store, path));
    rebind(&handler, &project, docs_config(&paths[..1]));
    // The scope of the first pass is remembered, so the sweep's read is the first to meet the record.
    let refused = count(&handler, "documents_refused");
    commit_unrecorded(&store);
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "documents_refused") - refused, 1);
    assert_eq!(evidence_is_live(&store, &rows), [true, true]);
    store.fail_commit_record_writes_for_test(false);

    let repository = commit_repository(&project);
    let root = repository.strip_prefix("git:").unwrap();
    let objects = project.join(".git/objects");
    std::fs::remove_file(objects.join(&root[..2]).join(&root[2..])).unwrap();
    handler.source_capture.forget_memo_for_test();
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_refused") - refused, 2);
    assert_eq!(captured_paths(&store), paths[..1]);
    assert_eq!(evidence_is_live(&store, &rows), [true, false]);
}

/// Two open sessions of one project hold different lists, as an older harness and a newer one do, and compose in turn: the pass that composed last decides. It rejects a sweep made once for a list, a route or a session: the document that the older session published again would stay under a list that does not name it.
#[tokio::test]
async fn the_list_of_the_pass_that_composed_last_decides_between_two_routes() {
    let both = ["ARCHITECTURE.md", "docs/GUIDE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&both), true).await;
    std::fs::create_dir_all(project.join("docs")).unwrap();
    std::fs::write(project.join("ARCHITECTURE.md"), "# kept\n").unwrap();
    std::fs::write(project.join("docs/GUIDE.md"), "# guide\n").unwrap();
    let store = kernel_store(&handler);
    let routes = [(8, "ses-old", &both[..]), (9, "ses-new", &both[..1])];
    for (route, session, list) in routes {
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", session);
        bound.config = docs_config(list);
        handler.bind_route(test_route(route), bound);
    }
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "hello")];
    for round in 0..3 {
        for (route, session, list) in routes {
            let mut request = transform_with(&window, "base-1");
            request["session_id"] = json!(session);
            // A changed render configuration makes an open session compose anew.
            request["render_config"] = json!(format!("round-{round}"));
            pass_on(&handler, test_route(route), request).await;
            settle(&handler).await;
            assert_eq!(captured_paths(&store), list, "{session}, round {round}");
            // Each return of the guide publishes its untouched file anew.
            let guides = document_identities(&store, "docs/GUIDE.md");
            let revisions: Vec<String> = guides.into_iter().map(|(_, revision)| revision).collect();
            let returned = (list.len() == both.len()).then(|| (round + 1).to_string());
            assert_eq!(revisions, Vec::from_iter(returned));
        }
    }
}

/// A document that a memory cites loses its row to each cause, a deleted file, a path off the list and a newer text, and its evidence is read by its id as before. It rejects an end that takes cited evidence, and one that gives up the row for the citation.
#[tokio::test]
async fn a_document_that_a_memory_cites_keeps_its_evidence_behind_its_rows_end() {
    let paths = ["GONE.md", "EDITED.md", "UNLISTED.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    for path in paths {
        std::fs::write(project.join(path), format!("# {path}\n")).unwrap();
    }
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let cited = paths.map(|path| captured_document(&store, path));
    for (path, row) in paths.iter().zip(&cited) {
        cite(&store, &project, &format!("mem-{path}"), row);
    }

    rebind(&handler, &project, docs_config(&paths[..2]));
    std::fs::remove_file(project.join("GONE.md")).unwrap();
    std::fs::write(project.join("EDITED.md"), "# newer\n").unwrap();
    document_pass(&handler, "base-2").await;
    let newer = captured_document(&store, "EDITED.md");
    assert_eq!(bytes_of(&store, &newer), "# newer\n");
    assert_eq!(captured_paths(&store), ["EDITED.md"]);
    assert_eq!(evidence_is_live(&store, &cited), [true; 3]);
}

/// What ends no document, each beside a document that does end: two passes that reuse their prompt block behind an emptied list, one that publishes nothing and one that publishes a new message, and, at the composition behind it, a document of another project and a row of another domain at paths that the list does not name. It rejects a sweep at a pass that composed nothing and a sweep by path alone.
#[tokio::test]
async fn a_reused_block_another_project_and_another_domain_end_no_document() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# own\n").unwrap();
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "hello")];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let own = captured_document(&store, "ARCHITECTURE.md");

    let other = dir.path().join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("STRUCTURE.md"), "# another project\n").unwrap();
    document_pass_at(&handler, &other, 300, "base-o").await;
    let of_other_project = captured_document(&store, "STRUCTURE.md");
    publish_under_another_domain(&store, &project, &["FOREIGN.md".to_owned()]);
    let of_other_domain = captured_document(&store, "FOREIGN.md");
    let rows = [own, of_other_project, of_other_domain];
    assert_eq!(evidence_is_live(&store, &rows), [true; 3]);

    rebind(&handler, &project, docs_config(&[]));
    let tip = capture_tip(&handler);
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    assert_eq!(capture_tip(&handler), tip);
    assert_eq!(evidence_is_live(&store, &rows), [true; 3]);
    let next = opencode_user("msg_u2", 1_700_000_001_000, "and again");
    let published = count(&handler, "units_published");
    let longer = [&window[..], &[next]].concat();
    pass(&handler, transform_with(&longer, "base-1")).await;
    settle(&handler).await;
    assert_eq!(count(&handler, "units_published") - published, 1);
    assert_eq!(evidence_is_live(&store, &rows), [true; 3]);

    document_pass(&handler, "base-2").await;
    assert_eq!(captured_paths(&store), ["FOREIGN.md", "STRUCTURE.md"]);
    assert_eq!(evidence_is_live(&store, &rows), [false, true, true]);
}

/// A `project_docs.files` that the loader refuses, or a `project_docs` that is no object, stands for no list of the user's: the default documents are read and captured in its place, and a document of the earlier list stays, also with its file changed. A valid shorter list then ends it. It rejects a sweep by the default list that stands in for the refused one.
#[tokio::test]
async fn a_refused_list_ends_no_document() {
    let loaded = |block: Value| {
        let user = json!({ "project_docs": block });
        let (read, _) = crate::config::merge_tiers_with_warnings(Some(&user), None);
        DaemonConfig {
            project_doc_files: read.project_doc_files,
            project_doc_files_refused: read.project_doc_files_refused,
            ..capture_config(true)
        }
    };
    let listed = |path: &str| loaded(json!({ "files": [path] }));
    let (handler, _dir, project) = capture_handler(listed("GUIDE.md"), true).await;
    std::fs::write(project.join("GUIDE.md"), "# guide\n").unwrap();
    std::fs::write(project.join("ARCHITECTURE.md"), "# default\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let guide = [captured_document(&store, "GUIDE.md")];
    std::fs::write(project.join("GUIDE.md"), "# changed\n").unwrap();
    for (round, refused) in [
        json!({ "files": ["GUIDE.md", "GUIDE.md"] }),
        json!({ "files": "GUIDE.md" }),
        json!(["GUIDE.md"]),
    ]
    .into_iter()
    .enumerate()
    {
        rebind(&handler, &project, loaded(refused));
        document_pass(&handler, &format!("base-r{round}")).await;
        assert_eq!(captured_paths(&store), ["ARCHITECTURE.md", "GUIDE.md"]);
        assert_eq!(evidence_is_live(&store, &guide), [true]);
    }
    assert_eq!(count(&handler, "documents_retired"), 0);
    rebind(&handler, &project, listed("ARCHITECTURE.md"));
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "documents_retired"), 1);
    assert_eq!(captured_paths(&store), ["ARCHITECTURE.md"]);
    assert_eq!(evidence_is_live(&store, &guide), [false]);
}

/// A user's file that names no list can have it under a misspelled key or in a `project_docs` that a second one replaced: a composition ends no copy off the default list that stands in. One that names a list ends the copies that it leaves out, whatever else it holds, and so does one that names none and holds no such key, also beside a fault that can hide none. It rejects a composition that goes by the default list for a misspelled one, and one that lets any fault of the file hold an end back.
#[tokio::test]
async fn a_list_under_a_misspelled_key_ends_no_document() {
    let (handler, dir, project) = capture_handler(docs_config(&["GUIDE.md"]), true).await;
    std::fs::write(project.join("GUIDE.md"), "# guide\n").unwrap();
    let store = kernel_store(&handler);
    let file = dir.path().join("eidnara.jsonc");
    let on = r#""source_capture": { "enabled": true }"#;
    // Eight keys more that stand twice, each ahead of `project_docs` in order, fill what the log tells of.
    let others = "$schema allow_home_project cache_ttl clear_reasoning_age command compaction disabled_hooks host";
    let twice: String = (others.split(' '))
        .map(|key| format!(r#""{key}": {{}}, "{key}": {{}}, "#))
        .collect();
    let hidden = r#""project_docs": { "files": ["GUIDE.md"] }, "project_docs": {}"#;
    let behind_eight_others = twice + hidden;
    for (round, (rest, stays)) in [
        (r#""project_doc": { "files": ["GUIDE.md"] }"#, true),
        (r#""project_docs": { "file": ["GUIDE.md"] }"#, true),
        (
            r#""project_docs": { "files": ["GUIDE.md"] }, "project_docs": {}"#,
            true,
        ),
        (&*behind_eight_others, true),
        (r#""project_docs": {}"#, false),
        (r#""language": "en", "language": "de""#, false),
        (r#""langauge": "de""#, false),
        (r#""verifier": { "enabeld": true }"#, false),
        (
            r#""project_docs": { "files": [] }, "no_such_key": []"#,
            false,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        rebind(&handler, &project, docs_config(&["GUIDE.md"]));
        document_pass(&handler, &format!("listed-{round}")).await;
        assert_eq!(captured_paths(&store), ["GUIDE.md"]);
        std::fs::write(&file, format!("{{ {on}, {rest} }}")).unwrap();
        let read = ConfigCache::default().effective_for_paths(&file, &project);
        let config = DaemonConfig {
            project_doc_files: read.project_doc_files,
            project_doc_files_refused: read.project_doc_files_refused,
            ..capture_config(true)
        };
        rebind(&handler, &project, config);
        document_pass(&handler, &format!("read-{round}")).await;
        assert_eq!(captured_paths(&store) == ["GUIDE.md"], stays, "{rest}");
    }
}

/// What the maintenance pass asks for its list: the user's file under the configuration home `home`, by a clock that stands still, so that a slow look is no answer of its own.
fn listed_under(home: &Path) -> UserConsent<Option<Vec<DocumentPath>>> {
    let _clock = crate::memory_capture::stepped_clock::SteppedClock::new().lent_here();
    let home = home.as_os_str().to_owned();
    let base = move || (Some(home.clone()), None);
    UserConsent::of_user_tier(base, ConfigCache::listed_documents)
}

/// The list of `paths`, as the user's file gives it.
fn list_of(paths: &[&str]) -> Option<Vec<DocumentPath>> {
    Some(crate::project_docs::admit_document_paths(paths).unwrap())
}

/// A maintenance pass by `listed`, held where it has chosen the first row to end and has not ended it. The answer lets it go on and gives its own.
fn held_pass(
    handler: &Handler,
    listed: Option<Vec<DocumentPath>>,
) -> impl FnOnce() -> Result<bool, kernel::KernelError> {
    let (capture, store) = (Arc::clone(&handler.source_capture), kernel_store(handler));
    let ((reached, at), (go, goes)) = (mpsc::channel(), mpsc::channel());
    let asked = std::cell::Cell::new(0);
    // Asked at the start, ahead of the page, and behind the list's second read.
    let cancelled = move || {
        asked.set(asked.get() + 1);
        if asked.get() == 3 {
            reached.send(()).unwrap();
            goes.recv().unwrap();
        }
        false
    };
    let listed = UserConsent::of(move || listed.clone());
    let pass = std::thread::spawn(move || capture.end_unlisted(&store, &listed, &cancelled));
    at.recv().expect("the pass chooses a row");
    move || {
        go.send(()).unwrap();
        pass.join().unwrap()
    }
}

/// Writes the user's file under `home`, with memory and both switches that store documents at `on`.
fn write_list(home: &Path, on: bool, files: &[&str]) {
    let switch = json!({ "enabled": on });
    let file = json!({ "memory": switch, "source_capture": switch, "memory_reviewer": switch, "project_docs": { "files": files } });
    std::fs::create_dir_all(home.join("eidnara")).unwrap();
    std::fs::write(home.join("eidnara/eidnara.jsonc"), file.to_string()).unwrap();
}

/// The maintenance pass ends each copy that the user's list does not name, with no session and with memory and the switches on or off: in two projects, one of them archived, and in one whose checkout is gone. A listed file keeps its copies, also where it is gone. The evidence ends with its row, but for what a memory cites; a row of another domain stays, and the pass behind it writes nothing. It rejects a pass that acts on one project alone, one that looks at the files, one that waits for a switch, and one that takes cited evidence.
#[tokio::test]
async fn a_maintenance_pass_ends_a_document_off_the_list_in_every_project() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let [other, gone, home] = ["other", "gone", "home"].map(|name| dir.path().join(name));
    for (route, root) in (300..).zip([&project, &other, &gone]) {
        std::fs::create_dir_all(root).unwrap();
        for path in ["ARCHITECTURE.md", "STRUCTURE.md"] {
            std::fs::write(root.join(path), format!("# {path} of {route}\n")).unwrap();
        }
        document_pass_at(&handler, root, route, "base-1").await;
    }
    let store = kernel_store(&handler);
    let captured = live(&store, OccurrenceClass::RepositoryDocuments);
    let named = |rows: &[LiveDescriptor], name: &str| -> Vec<LiveDescriptor> {
        let is_named = |row: &&LiveDescriptor| identity_of(row)[2].1 == name;
        rows.iter().filter(is_named).cloned().collect()
    };
    let (kept, ended) = (
        named(&captured, "ARCHITECTURE.md"),
        named(&captured, "STRUCTURE.md"),
    );
    assert_eq!((kept.len(), ended.len()), (3, 3));
    cite(&store, &project, "mem-cites", &ended[0]);
    let foreign: Vec<String> = (0..600).map(|n| format!("foreign/{n}.md")).collect();
    publish_under_another_domain(&store, &project, &foreign);
    std::fs::remove_dir_all(&gone).unwrap();
    std::fs::remove_file(other.join("ARCHITECTURE.md")).unwrap();
    let archived = kernel_routes::ProjectBinding::new(&other);
    kernel_routes::archive::tests::log_archive(&store, archived.digest(), "archived", 0);

    let listed = listed_under(&home);
    let pass = || {
        let tip = store.tip().unwrap();
        let ended = handler
            .source_capture
            .end_unlisted(&store, &listed, &|| false);
        let rows = live(&store, OccurrenceClass::RepositoryDocuments);
        assert_eq!(named(&rows, "foreign/7.md").len(), 1);
        let own = rows.len() - foreign.len();
        (ended.unwrap(), store.tip().unwrap() - tip, own)
    };
    write_list(&home, true, &["ARCHITECTURE.md", "STRUCTURE.md"]);
    assert_eq!(pass(), (false, 0, 6));
    write_list(&home, true, &["ARCHITECTURE.md"]);
    assert_eq!(pass(), (true, 3, 3));
    assert_eq!(evidence_is_live(&store, &ended), [true, false, false]);
    assert_eq!(pass(), (false, 0, 3));
    write_list(&home, false, &["ARCHITECTURE.md"]);
    assert_eq!(pass(), (false, 0, 3));
    assert_eq!(evidence_is_live(&store, &kept), [true; 3]);
    write_list(&home, false, &[]);
    assert_eq!(pass(), (true, 3, 0));
    assert_eq!(evidence_is_live(&store, &kept), [false; 3]);
    assert_eq!(pass(), (false, 0, 0));
}

/// Only a list that the user wrote ends a copy in a maintenance pass. A file that is gone, that cannot be read or parsed, that gives no object, that names no list, that is refused or whose list is refused, and one with a key twice or a key that Eidnara does not know ends none, each behind a list that the daemon has read and that leaves a live copy out. An `eidnara.json` counts where the `eidnara.jsonc` beside it stays gone for longer than a save has it aside. It rejects a pass that goes by that earlier list, one that takes any of these for the default list or for an empty one, one that reads a misspelled key as no word on the list, and one that takes the file beside at its first look, also where it has read that file before.
#[tokio::test]
async fn only_a_list_that_the_user_wrote_ends_a_document_in_a_maintenance_pass() {
    let paths = ["ARCHITECTURE.md", "GUIDE.md"];
    let (handler, dir, project) = capture_handler(docs_config(&paths), true).await;
    for path in paths {
        std::fs::write(project.join(path), format!("# {path}\n")).unwrap();
    }
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let home = dir.path().join("home");
    let file = home.join("eidnara/eidnara.jsonc");
    let listed = listed_under(&home);
    let pass = || {
        let capture = &handler.source_capture;
        let ended = capture.end_unlisted(&store, &listed, &|| false).unwrap();
        (ended, captured_paths(&store), store.tip().unwrap())
    };
    let stays = (
        false,
        paths.map(str::to_owned).to_vec(),
        store.tip().unwrap(),
    );
    // The daemon reads a list that leaves both copies out, and no pass runs by it.
    let reads_a_shorter_list = || {
        write_list(&home, true, &[]);
        assert_eq!(listed.word(), list_of(&[]));
    };
    for untold in [
        None,
        Some("{"),
        Some("[]"),
        Some("{}"),
        Some(r#"{ "project_docs": {} }"#),
        Some(r#"{ "project_docs": [] }"#),
        Some(r#"{ "project_docs": { "files": "GUIDE.md" } }"#),
        Some(r#"{ "project_docs": { "files": ["A.md", "A.md"] } }"#),
        Some(r#"{ "project_docs": { "files": ["../A.md"] } }"#),
        Some(r#"{ "compaction": 1, "project_docs": { "files": [] } }"#),
        Some(r#"{ "project_doc": { "files": [] } }"#),
        Some(r#"{ "project_docs": { "file": [] } }"#),
        Some(r#"{ "project_docs": { "files": [], "file": ["GUIDE.md"] } }"#),
        Some(r#"{ "project_docs": { "files": [] }, "project_doc": { "files": ["GUIDE.md"] } }"#),
        Some(r#"{ "project_docs": { "files": [] }, "source_capture": { "enabeld": false } }"#),
        Some(
            r#"{ "project_docs": { "files": [] }, "command": { "a": { "template": "b", "temlpate": "c" } } }"#,
        ),
        Some(
            r#"{ "project_docs": { "files": [] }, "memory": { "auto_search": { "enabeld": 1 } } }"#,
        ),
        Some(r#"{ "project_docs": { "files": ["GUIDE.md"] }, "project_docs": { "files": [] } }"#),
    ] {
        reads_a_shorter_list();
        match untold {
            None => std::fs::remove_file(&file).unwrap(),
            Some(text) => std::fs::write(&file, text).unwrap(),
        }
        assert_eq!(listed.word(), None, "{untold:?}");
        assert_eq!(pass(), stays, "{untold:?}");
    }
    reads_a_shorter_list();
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    assert_eq!(pass(), stays, "a directory in the file's place");
    std::fs::remove_dir(&file).unwrap();
    // A key that Eidnara knew once holds no list back.
    let written = r#"{ "transform_mode": 1, "project_docs": { "files": ["GUIDE.md"] } }"#;
    std::fs::write(&file, written).unwrap();
    let (ended, left, _) = pass();
    assert_eq!((ended, left), (true, vec!["GUIDE.md".to_owned()]));

    // One cache asked again with no home to read under has the file of the call before it still at hand.
    let mut cache = ConfigCache::default();
    let under = home.as_os_str();
    assert_eq!(
        cache.listed_documents(Some(under), None),
        list_of(&["GUIDE.md"])
    );
    assert_eq!(cache.listed_documents(None, None), None);
    let relative = std::ffi::OsStr::new("home");
    assert_eq!(cache.listed_documents(Some(relative), None), None);

    // A save has the file aside as the daemon looks, and a file beside it lists nothing. The daemon has read neither yet, the one or the other.
    let (aside, beside) = (file.with_extension("aside"), file.with_extension("json"));
    std::fs::write(&beside, r#"{ "project_docs": { "files": [] } }"#).unwrap();
    let directory = std::fs::File::open(home.join("eidnara")).unwrap();
    // The directory has changed just now, however long this test stood still since.
    let ends_by = |save: Box<dyn FnOnce()>| {
        let ahead = std::time::SystemTime::now() + Duration::from_secs(3_600);
        directory.set_modified(ahead).unwrap();
        crate::config::SAVE_ENDS.set(Some(save));
    };
    for mut cache in [ConfigCache::default(), cache] {
        for _ in 0..2 {
            std::fs::rename(&file, &aside).unwrap();
            let (from, to) = (aside.clone(), file.clone());
            ends_by(Box::new(move || std::fs::rename(from, to).unwrap()));
            let read = cache.listed_documents(Some(under), None);
            assert_eq!(read, list_of(&["GUIDE.md"]));
            std::fs::remove_file(&file).unwrap();
            ends_by(Box::new(|| ()));
            assert_eq!(cache.listed_documents(Some(under), None), list_of(&[]));
            std::fs::write(&file, written).unwrap();
        }
    }
}

/// The list is read ahead of the rows and again ahead of each end. One that grows behind the first read keeps the copy that a session stored under it, and one that grows, or a shutdown that comes, behind the first of two ends keeps the second row. An end that the store's writer keeps waiting is given up, since the list can change meanwhile. It rejects a pass that reads the list once, one that reads it again ahead of its first end alone, and one that waits for the writer.
#[tokio::test]
async fn a_list_that_grows_ahead_of_an_end_keeps_the_copy() {
    let paths = ["A.md", "B.md", "C.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    for path in paths {
        std::fs::write(project.join(path), format!("# {path}\n")).unwrap();
    }
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let capture = &handler.source_capture;
    // The empty list for the first `shorter` reads, and then the one that names every document.
    let grows = |shorter: u64, reads: &Arc<AtomicU64>| {
        let (reads, empty, full) = (Arc::clone(reads), list_of(&[]), list_of(&paths));
        UserConsent::of(move || {
            let is_early = reads.fetch_add(1, Ordering::SeqCst) < shorter;
            if is_early {
                empty.clone()
            } else {
                full.clone()
            }
        })
    };
    let left = || (captured_paths(&store).len(), store.tip().unwrap());
    let (all, tip) = left();
    assert_eq!(all, 3);

    let reads = Arc::default();
    let listed = grows(1, &reads);
    assert_eq!(capture.end_unlisted(&store, &listed, &|| false), Ok(true));
    assert_eq!(reads.load(Ordering::SeqCst), 2);
    assert_eq!(capture.end_unlisted(&store, &listed, &|| false), Ok(false));
    assert_eq!(left(), (3, tip));

    let reads = Arc::default();
    let listed = grows(2, &reads);
    assert_eq!(capture.end_unlisted(&store, &listed, &|| false), Ok(true));
    assert_eq!(reads.load(Ordering::SeqCst), 3);
    assert_eq!(left(), (2, tip + 1));

    let listed = grows(u64::MAX, &Arc::default());
    let stops = || store.tip() != Ok(tip + 1);
    assert_eq!(capture.end_unlisted(&store, &listed, &stops), Ok(true));
    assert_eq!(left(), (1, tip + 2));
    assert_eq!(capture.end_unlisted(&store, &listed, &|| true), Ok(true));
    assert_eq!(left(), (1, tip + 2), "no end behind a shutdown");

    // Another connection writes for longer than an end waits for it.
    let kernel_db = project.parent().unwrap().join("kernel/kernel.sqlite");
    let other = rusqlite::Connection::open(kernel_db).unwrap();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert_eq!(capture.end_unlisted(&store, &listed, &|| false), Ok(true));
    other.execute_batch("ROLLBACK").unwrap();
    assert_eq!(left(), (1, tip + 2));
    assert_eq!(capture.end_unlisted(&store, &listed, &|| false), Ok(true));
    assert_eq!(left(), (0, tip + 3));
}

/// Between a pass's choice of a row and its end, a session ends the row, or puts a newer revision in its place while a memory cites the old text. The pass leaves the row as the session left it, with the text that the newer revision left standing, and writes nothing. A session that finds a row ended by a pass counts no end of its own. It rejects an end by the id alone, which takes that text once the memory is gone, and a commit that says of an end that was none.
#[tokio::test]
async fn a_row_that_ended_since_the_pass_chose_it_is_left() {
    let (handler, _dir, project) = capture_handler(docs_config(&["GUIDE.md"]), true).await;
    std::fs::write(project.join("GUIDE.md"), "# first\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let first = captured_document(&store, "GUIDE.md");
    cite(&store, &project, "mem-cites", &first);

    let goes_on = held_pass(&handler, list_of(&[]));
    std::fs::write(project.join("GUIDE.md"), "# second\n").unwrap();
    document_pass(&handler, "base-2").await;
    store
        .commit(kernel_route_fixtures::intent("end"), |envelope| {
            envelope.retire_decision("mem-cites")?;
            Ok(String::new())
        })
        .unwrap();
    let second = captured_document(&store, "GUIDE.md");
    let rows = [first, second];
    assert_eq!(evidence_is_live(&store, &rows), [true; 2]);
    let tip = store.tip();
    assert_eq!(goes_on(), Ok(false));
    assert_eq!(store.tip(), tip);
    assert_eq!(evidence_is_live(&store, &rows), [true; 2]);

    let goes_on = held_pass(&handler, list_of(&[]));
    rebind(&handler, &project, docs_config(&[]));
    document_pass(&handler, "base-3").await;
    assert_eq!(captured_paths(&store), [""; 0]);
    let tip = store.tip();
    assert_eq!(goes_on(), Ok(false));
    assert_eq!(store.tip(), tip);
    assert_eq!(evidence_is_live(&store, &rows), [true, false]);

    // The other way about: a pass ends the row between a session's look at the gone file and its own end of the row.
    rebind(&handler, &project, docs_config(&["GUIDE.md"]));
    document_pass(&handler, "base-4").await;
    std::fs::remove_file(project.join("GUIDE.md")).unwrap();
    let (capture, beside) = (Arc::downgrade(&handler.source_capture), Arc::clone(&store));
    let ends_first = move || {
        let emptied = UserConsent::of(|| list_of(&[]));
        let ended = (capture.upgrade().unwrap()).end_unlisted(&beside, &emptied, &|| false);
        assert_eq!(ended, Ok(true));
    };
    let hook = &handler.source_capture.between_document_retire_and_publish;
    *hook.lock().unwrap() = Some(Arc::new(ends_first));
    let counted = count(&handler, "documents_retired");
    document_pass(&handler, "base-5").await;
    assert_eq!(captured_paths(&store), [""; 0]);
    assert_eq!(count(&handler, "documents_retired"), counted);
}

/// A restore between a pass's choice of a row and its end gives the row's id to the document that the restored history captures. The pass ends nothing of that history by the earlier choice, and the next one reads its rows anew. It rejects an end that does not ask for the history that the row was read in.
#[tokio::test]
async fn a_restore_behind_the_choice_of_a_row_leaves_the_restored_history() {
    let (handler, _dir, project) = capture_handler(docs_config(&["GUIDE.md"]), true).await;
    let store = kernel_store(&handler);
    let backups = tempfile::tempdir().unwrap();
    let private = <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700);
    std::fs::set_permissions(backups.path(), private).unwrap();
    let backup = store
        .backup(kernel::BackupRequest {
            destination_directory: backups.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(30),
            capture_pin_expires_at: None,
        })
        .unwrap();
    std::fs::write(project.join("GUIDE.md"), "# guide\n").unwrap();
    document_pass(&handler, "base-1").await;
    let chosen = captured_document(&store, "GUIDE.md");

    let goes_on = held_pass(&handler, list_of(&[]));
    store.restore(&backup.destination_path).unwrap();
    handler.source_capture.forget_memo_for_test();
    document_pass(&handler, "base-2").await;
    let restored = captured_document(&store, "GUIDE.md");
    assert_eq!(restored.object_id, chosen.object_id);
    let tip = store.tip();
    assert_eq!(goes_on(), Err(kernel::KernelError::InvalidInput));
    assert_eq!(store.tip(), tip);
    assert_eq!(captured_paths(&store), ["GUIDE.md"]);
    let emptied = UserConsent::of(|| list_of(&[]));
    let capture = &handler.source_capture;
    assert_eq!(capture.end_unlisted(&store, &emptied, &|| false), Ok(true));
    assert_eq!(captured_paths(&store), [""; 0]);
}

/// A walk goes page by page, asks for a shutdown ahead of each, and goes on where the call before it stopped, so that rows which stay do not hold a later page back for good. Of 260 captured documents one at least stands behind the first page of 256. It rejects a pass of one page, a walk that begins anew behind a stop, and one that reads the rows again with list and tip unchanged.
#[tokio::test]
async fn a_walk_goes_on_behind_the_page_it_stopped_at() {
    let (handler, _dir, project) = capture_handler(docs_config(&["GUIDE.md"]), true).await;
    std::fs::write(project.join("GUIDE.md"), "# guide\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let named = |prefix: &str, count: usize| -> Vec<String> {
        (0..count).map(|n| format!("{prefix}/{n:03}.md")).collect()
    };
    let foreign = named("foreign", 300);
    publish_under_another_domain(&store, &project, &foreign);
    let asked = AtomicU64::new(0);
    let capture = &handler.source_capture;
    let ends_by = |list: &[&str], stops_at: u64| {
        asked.store(0, Ordering::SeqCst);
        let list = list_of(list);
        let listed = UserConsent::of(move || list.clone());
        let stops = || asked.fetch_add(1, Ordering::SeqCst) + 1 == stops_at;
        let ended = capture.end_unlisted(&store, &listed, &stops).unwrap();
        (ended, asked.load(Ordering::SeqCst))
    };
    // Each call asks at its start and ahead of each page: the first one stops ahead of the second page.
    assert_eq!(ends_by(&["GUIDE.md"], 3), (true, 3));
    // A commit behind the walk's start can stand ahead of its place, so more is left at its end.
    store
        .commit(
            kernel_route_fixtures::intent("moves"),
            |_| Ok(String::new()),
        )
        .unwrap();
    assert_eq!(ends_by(&["GUIDE.md"], 0), (true, 2));
    assert_eq!(ends_by(&["GUIDE.md"], 0), (false, 3));
    assert_eq!(ends_by(&["GUIDE.md"], 0), (false, 1));

    publish_under(&store, &project, "harness-capture", &named("own", 260));
    assert_eq!(captured_paths(&store).len(), 561);
    while ends_by(&["GUIDE.md"], 0).0 {}
    let mut left = foreign;
    left.insert(0, "GUIDE.md".to_owned());
    assert_eq!(captured_paths(&store), left);
}

/// A row that the Kernel cannot read, and one whose end has a receipt already, stay and are told once for a list and a tip, and the copies of other projects beside them end. A pass that stops within a page goes on behind the last row that it looked at. It rejects a pass that one such row ends, one that counts a repeated receipt as an end, and one that begins the page anew.
#[tokio::test]
async fn a_row_that_fails_its_checks_holds_no_other_copy_back() {
    let stops = |at: u32| {
        let asked = std::cell::Cell::new(0);
        move || {
            asked.set(asked.get() + 1);
            asked.get() == at
        }
    };
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let roots = ["a", "b", "c", "d", "e"].map(|name| dir.path().join(name));
    for (route, root) in (300..).zip(&roots) {
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(root.join("STRUCTURE.md"), format!("# of {route}\n")).unwrap();
        document_pass_at(&handler, root, route, "base-1").await;
    }
    let store = kernel_store(&handler);
    let capture = &handler.source_capture;
    let listed = UserConsent::of(|| list_of(&[]));
    let pass = |stops_at: u32| {
        let (mut ended, mut unsound) = (0, 0);
        let left =
            capture.walk_unlisted(&store, &listed, &stops(stops_at), &mut ended, &mut unsound);
        (left, ended, unsound)
    };
    let rows = live(&store, OccurrenceClass::RepositoryDocuments);
    let ids: Vec<&str> = rows.iter().map(|row| row.object_id.as_str()).collect();
    assert_eq!(ids.len(), 5);
    let kernel_db = project.parent().unwrap().join("kernel/kernel.sqlite");
    let kernel_db = rusqlite::Connection::open(kernel_db).unwrap();
    let broken = "UPDATE observations SET observation_payload=x'00' WHERE object_id=?1";
    assert_eq!(kernel_db.execute(broken, [ids[4]]), Ok(1));
    // A receipt of an end that was none, and one under the same key for another request.
    for (id, another) in [(ids[1], None), (ids[2], Some("2".repeat(64)))] {
        let digest = kernel::source_identity::identity_digest(id.as_bytes());
        let told = kernel::CommitIntent {
            producer: source_capture::PRODUCER.to_owned(),
            operation_key: format!("source-document-retire:{digest}"),
            request_digest: another.unwrap_or(digest),
            actor: "repository".to_owned(),
            cause: "an end that was none".to_owned(),
        };
        store.commit(told, |_| Ok(String::new())).unwrap();
    }
    // Asked at the start, ahead of the page and ahead of each end: the fifth time is behind the row with the receipt.
    assert_eq!(pass(5), (Ok(true), 1, 2));
    assert_eq!(pass(0), (Ok(true), 1, 2), "the rows behind it alone");
    // The tip has moved since that walk began, so the next pass walks once more, and the one behind it does not.
    assert_eq!(pass(0), (Ok(false), 0, 3));
    assert_eq!(pass(0), (Ok(false), 0, 0));
}

/// The running loop ends the copies, asks for its next pass early behind that or behind a sweep that had work, and else idles. It rejects a loop that leaves the step out, one that takes the end for no work or always for some, and one that forgets the sweep's work for the step's answer.
#[tokio::test(start_paused = true)]
async fn the_maintenance_loop_ends_documents_off_the_list_and_idles_behind_it() {
    let paths = ["ARCHITECTURE.md", "GUIDE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    for path in paths {
        std::fs::write(project.join(path), format!("# {path}\n")).unwrap();
    }
    // The seconds at which the first `count` passes of a loop by `list` begin.
    let passes_by = |list: &[&str], count: usize| {
        let (seen, mut passes) = tokio::sync::mpsc::unbounded_channel();
        let started = tokio::time::Instant::now();
        let (list, cancel) = (list_of(list), CancellationToken::new());
        let task = tokio::spawn(crate::memory_reviewer::lifecycle::run(
            Arc::default(),
            handler.store().unwrap(),
            Arc::clone(&handler.kernel),
            Arc::clone(&handler.source_capture),
            crate::memory_reviewer::lifecycle::CandidateStep {
                counts: Arc::default(),
                enabled: Arc::new(move || seen.send(started.elapsed().as_secs()).is_err()),
                sweep: Default::default(),
            },
            UserConsent::of(move || list.clone()),
            cancel.clone(),
        ));
        async move {
            let mut begun = Vec::new();
            for _ in 0..count {
                begun.push(passes.recv().await.unwrap());
            }
            cancel.cancel();
            task.await.unwrap();
            begun
        }
    };
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    // The sweep has a deleted session's text to take, and the list names every copy.
    capture_texts(&handler, &project, &made_up(1)).await;
    consumers_have_passed(&store);
    while maintain(&handler) {}
    end_session_with_no_hand_over(&store, &project);
    assert_eq!(passes_by(&paths, 2).await, [0, 5]);
    while maintain(&handler) {}
    assert_eq!(passes_by(&paths[..1], 3).await, [0, 5, 35]);
    assert_eq!(captured_paths(&store), paths[..1]);
}

/// Composes a pass of session `ses-{route}` on `route`, anew for each `render`, and returns the answer's after-response work, in which its capture job waits.
async fn composed(handler: &Handler, route: u16, render: &str) -> crate::dispatch::AfterResponse {
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "hello")];
    let mut request = transform_with(&window, "base-1");
    request["session_id"] = json!(format!("ses-{route}"));
    request["render_config"] = json!(render);
    let request = handler.test_client_prepare_request(request);
    let answer = handler.handle_transform_for_test(test_route(route), request.clone());
    let mut answer = answer.await;
    let after = answer.take_after_response().expect("a charged window");
    let applied = handler.test_client_apply(&request, answer);
    assert!(matches!(applied, PreparedOutcome::Response(_)));
    after
}

/// Binds session `ses-{route}` of the project at `root` to `route` with `list`.
fn bind_listed(handler: &Handler, root: &Path, route: u16, list: &[&str]) {
    let session = format!("ses-{route}");
    let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", &session);
    bound.config = docs_config(list);
    handler.bind_route(test_route(route), bound);
}

/// A handoff that is dropped before its job runs counts the reads of its list as refused, and the next composition stores what it read. It rejects a drop that counts nothing.
#[tokio::test]
async fn a_handoff_dropped_unrun_counts_its_reads_as_refused() {
    let paths = ["ARCHITECTURE.md", "STRUCTURE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# read\n").unwrap();
    bind_listed(&handler, &project, 8, &paths);
    drop(composed(&handler, 8, "first").await);
    settle(&handler).await;
    assert_eq!(count(&handler, "documents_refused"), 2);
    let store = kernel_store(&handler);
    assert_eq!(captured_paths(&store), [""; 0]);
    composed(&handler, 8, "second").await.run();
    settle(&handler).await;
    assert_eq!(count(&handler, "documents_refused"), 2);
    assert_eq!(captured_paths(&store), ["ARCHITECTURE.md"]);
}

/// Two documents that a batch admits each and not together: one is published and the other is deferred, counted as refused, and stored by the next composition. It rejects a batch past its byte bound and a deferred document that no counter shows.
#[tokio::test]
async fn a_document_past_the_batchs_bytes_waits_for_the_next_composition() {
    let paths = ["ARCHITECTURE.md", "STRUCTURE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    for path in paths {
        std::fs::write(project.join(path), "words ".repeat(7 * 1024)).unwrap();
    }
    document_pass(&handler, "base-1").await;
    assert_eq!(count(&handler, "units_published"), 1);
    assert_eq!(count(&handler, "documents_refused"), 1);
    let store = kernel_store(&handler);
    assert_eq!(captured_paths(&store), paths[..1]);
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "units_published"), 2);
    assert_eq!(count(&handler, "documents_refused"), 1);
    assert_eq!(captured_paths(&store), paths);
}

/// A later composition whose list was applied holds off an earlier job though its own reads failed: here its repository identity cannot be derived. The earlier job's reads count as refused, and the document that the later list ended stays ended. It rejects a composition that counts as applied only once its reads were.
#[tokio::test]
async fn a_later_list_holds_off_an_earlier_job_though_its_own_reads_failed() {
    let both = ["ARCHITECTURE.md", "docs/GUIDE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&both), true).await;
    std::fs::create_dir_all(project.join("docs")).unwrap();
    std::fs::write(project.join("ARCHITECTURE.md"), "# kept\n").unwrap();
    std::fs::write(project.join("docs/GUIDE.md"), "# guide\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    assert_eq!(captured_paths(&store), both);
    bind_listed(&handler, &project, 8, &both);
    bind_listed(&handler, &project, 9, &both[..1]);
    let late = composed(&handler, 8, "first").await;

    let repository = commit_repository(&project);
    let root = repository.strip_prefix("git:").unwrap();
    let object = project.join(".git/objects").join(&root[..2]);
    let object = object.join(&root[2..]);
    let saved = std::fs::read(&object).unwrap();
    std::fs::remove_file(&object).unwrap();
    handler.source_capture.forget_memo_for_test();
    let refused = count(&handler, "documents_refused");
    composed(&handler, 9, "first").await.run();
    settle(&handler).await;
    assert_eq!(count(&handler, "documents_refused") - refused, 1);
    assert_eq!(captured_paths(&store), both[..1]);

    std::fs::write(&object, saved).unwrap();
    late.run();
    settle(&handler).await;
    assert_eq!(count(&handler, "documents_refused") - refused, 3);
    assert_eq!(captured_paths(&store), both[..1]);
}

/// A listed file that is gone, where a row of an earlier repository identity is live: the path counts as missing under the current identity, and the earlier row ends and counts as retired. It rejects a missing file that leaves the earlier identity's row.
#[tokio::test]
async fn a_missing_file_ends_the_row_of_an_earlier_identity() {
    let list = ["ARCHITECTURE.md"];
    let (handler, _dir, project) = capture_handler(docs_config(&list), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# gone\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let earlier = [captured_document(&store, "ARCHITECTURE.md")];
    commit_repository(&project);
    handler.source_capture.forget_memo_for_test();
    std::fs::remove_file(project.join("ARCHITECTURE.md")).unwrap();
    let missing = count(&handler, "documents_missing");
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "documents_missing") - missing, 1);
    assert_eq!(count(&handler, "documents_retired"), 1);
    assert_eq!(captured_paths(&store), [""; 0]);
    assert_eq!(evidence_is_live(&store, &earlier), [false]);
}

/// A pass that composed earlier and whose job runs behind the job of a later one applies nothing: the later list and the later text stay, whichever of the two lists is the shorter. The older session's next composition decides again, and a late job of another project applies its own. It rejects a rule by which the job that runs last decides, and one order kept for all projects.
#[tokio::test]
async fn a_late_job_of_an_earlier_composition_applies_nothing() {
    let both = ["ARCHITECTURE.md", "docs/GUIDE.md"];
    for (older, newer) in [(&both[..], &both[..1]), (&both[..1], &both[..])] {
        let (handler, dir, project) = capture_handler(docs_config(&both), true).await;
        let other = dir.path().join("other");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("ARCHITECTURE.md"), "# other\n").unwrap();
        std::fs::create_dir_all(project.join("docs")).unwrap();
        std::fs::write(project.join("ARCHITECTURE.md"), "# earlier\n").unwrap();
        std::fs::write(project.join("docs/GUIDE.md"), "# guide\n").unwrap();
        for (route, root, list) in [
            (8, &project, older),
            (9, &project, newer),
            (10, &other, &both[..]),
        ] {
            bind_listed(&handler, root, route, list);
        }
        let late = composed(&handler, 8, "first").await;
        let of_other = composed(&handler, 10, "first").await;
        std::fs::write(project.join("ARCHITECTURE.md"), "# later\n").unwrap();
        composed(&handler, 9, "first").await.run();
        settle(&handler).await;
        let store = kernel_store(&handler);
        let rows = live(&store, OccurrenceClass::RepositoryDocuments);
        assert_eq!(captured_paths(&store), newer);
        let (tip, refused) = (capture_tip(&handler), count(&handler, "documents_refused"));
        late.run();
        settle(&handler).await;
        assert_eq!(captured_paths(&store), newer);
        let architecture = captured_document(&store, "ARCHITECTURE.md");
        assert_eq!(bytes_of(&store, &architecture), "# later\n");
        assert_eq!(evidence_is_live(&store, &rows), vec![true; rows.len()]);
        assert_eq!(capture_tip(&handler), tip);
        let dropped = count(&handler, "documents_refused") - refused;
        assert_eq!(dropped, u64::try_from(older.len()).unwrap());

        composed(&handler, 8, "second").await.run();
        settle(&handler).await;
        assert_eq!(captured_paths(&store), older);

        of_other.run();
        settle(&handler).await;
        let captured = live(&store, OccurrenceClass::RepositoryDocuments);
        assert_eq!(captured.len(), older.len() + 1);
    }
}

/// A budget that ends while the plan reads the documents ends the batch: the job reports the deadline and counts its reads as refused, where the document it would have found unchanged stands. It rejects a read whose budget is looked at ahead of it alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_document_read_ends_with_the_jobs_budget() {
    let (handler, _dir, project) = capture_handler(docs_config(&["ARCHITECTURE.md"]), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# unchanged\n").unwrap();
    document_pass(&handler, "base-1").await;
    handler.source_capture.forget_memo_for_test();
    // Runs inside the plan's read, ahead of its last statement.
    *handler.source_capture.before_stale_sweep.lock().unwrap() = Some(Arc::new(|| {
        std::thread::sleep(source_capture::CAPTURE_BUDGET + Duration::from_millis(100))
    }));
    let (deadlines, refused) = (
        count(&handler, "deadline"),
        count(&handler, "documents_refused"),
    );
    document_pass(&handler, "base-2").await;
    settle_panicked(&handler, || count(&handler, "deadline") > deadlines).await;
    assert_eq!(count(&handler, "deadline") - deadlines, 1);
    assert_eq!(count(&handler, "documents_refused") - refused, 1);
    assert_eq!(captured_paths(&kernel_store(&handler)), ["ARCHITECTURE.md"]);
}

/// The sweep passes every page of the project's rows: eight documents end among 600 rows of another domain, which stand between them in the order that a page reads. It rejects a sweep of the first page alone, but where all eight stand in it, once in about a thousand runs.
#[tokio::test]
async fn an_emptied_list_ends_documents_on_every_page() {
    let paths = [
        "A.md", "B.md", "C.md", "D.md", "E.md", "F.md", "G.md", "H.md",
    ];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    for path in paths {
        std::fs::write(project.join(path), format!("# {path}\n")).unwrap();
    }
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    assert_eq!(captured_paths(&store), paths);
    let mut foreign: Vec<String> = (0..600).map(|n| format!("foreign/{n:03}.md")).collect();
    foreign.sort_unstable();
    publish_under_another_domain(&store, &project, &foreign);
    rebind(&handler, &project, docs_config(&[]));
    document_pass(&handler, "base-2").await;
    assert_eq!(captured_paths(&store), foreign);
}

/// The stored prompt text of `session_id` in the Memory Store.
fn stored_prompt(handler: &Handler, session_id: &str) -> String {
    let loaded = handler.store().unwrap().load(session_id).unwrap();
    let units = loaded.core.frozen_units.iter();
    units.map(|unit| unit.frozen_payload.as_str()).collect()
}

/// An open session sends a deleted file's text until its next composition, and that composition ends the captured document.
#[tokio::test]
async fn an_open_session_sends_a_deleted_document_until_its_next_composition() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let doc = project.join("ARCHITECTURE.md");
    std::fs::write(&doc, "# deleted while open\n").unwrap();
    let window = [opencode_user("msg_u1", 1_700_000_000_000, "hello")];
    let first = pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    assert!(first.to_string().contains("# deleted while open"));
    std::fs::remove_file(&doc).unwrap();

    let reused = pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;
    assert!(reused.to_string().contains("# deleted while open"));
    let store = kernel_store(&handler);
    assert_eq!(captured_paths(&store), ["ARCHITECTURE.md"]);

    let mut request = transform_with(&window, "base-1");
    request["render_config"] = json!("recompose");
    let composed = pass(&handler, request).await;
    settle(&handler).await;
    assert!(composed.to_string().contains("hello"));
    assert!(!composed.to_string().contains("# deleted while open"));
    assert_eq!(captured_paths(&store), [""; 0]);

    // The same session composes with an emptied list, and capture knows every message of its window already.
    std::fs::write(&doc, "# back\n").unwrap();
    for (config, render, left) in [
        (capture_config(true), "listed", &["ARCHITECTURE.md"][..]),
        (docs_config(&[]), "emptied", &[]),
    ] {
        rebind(&handler, &project, config);
        let mut request = transform_with(&window, "base-1");
        request["render_config"] = json!(render);
        pass(&handler, request).await;
        settle(&handler).await;
        assert_eq!(captured_paths(&store), left, "{render}");
    }
}

/// The session's row in the Memory Store holds a listed document's text with source capture on and off, until the next composition replaces it or the session is deleted. With source capture off the Kernel holds no row of the document.
#[tokio::test]
async fn a_session_keeps_its_last_compositions_document_text_with_source_capture_off_too() {
    for enabled in [false, true] {
        let (handler, _dir, project) = capture_handler(capture_config(enabled), true).await;
        let doc = project.join("ARCHITECTURE.md");
        std::fs::write(&doc, "# first text\n").unwrap();
        let window = [opencode_user("msg_u1", 1_700_000_000_000, "hello")];
        pass(&handler, transform_with(&window, "base-1")).await;
        settle(&handler).await;
        assert!(stored_prompt(&handler, SESSION).contains("# first text"));
        let captured = live(
            &kernel_store(&handler),
            OccurrenceClass::RepositoryDocuments,
        );
        assert_eq!(captured.len(), usize::from(enabled));

        std::fs::write(&doc, "# second text\n").unwrap();
        let mut request = transform_with(&window, "base-1");
        request["render_config"] = json!("recompose");
        pass(&handler, request).await;
        settle(&handler).await;
        let stored = stored_prompt(&handler, SESSION);
        assert!(stored.contains("# second text") && !stored.contains("# first text"));

        let deleted = delete_session(&handler, SESSION).await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        assert!(!stored_prompt(&handler, SESSION).contains("# second text"));
    }
}

fn nested_path_of(bytes: usize) -> String {
    let mut path = String::new();
    while path.len() + 201 < bytes {
        path.push_str(&"d".repeat(200));
        path.push('/');
    }
    path.push_str(&"f".repeat(bytes - path.len() - 3));
    path.push_str(".md");
    path
}

#[tokio::test]
async fn the_longest_admissible_path_captures_beside_a_sibling() {
    let long = nested_path_of(kernel::source_identity::MAX_IDENTITY_VALUE_BYTES);
    assert_eq!(
        long.len(),
        kernel::source_identity::MAX_IDENTITY_VALUE_BYTES
    );
    let paths = ["ARCHITECTURE.md", long.as_str()];
    let (handler, _dir, project) = capture_handler(docs_config(&paths), true).await;
    rebind(&handler, &project, docs_config(&paths));
    for path in paths {
        let file = project.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "# document\n").unwrap();
    }
    let refused = count(&handler, "documents_refused");
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    assert_eq!(count(&handler, "documents_refused"), refused);
    assert_eq!(document_identities(&store, "ARCHITECTURE.md").len(), 1);
    assert_eq!(document_identities(&store, &long).len(), 1);
}

/// A configured path whose parent is a symlink out of the root is unreadable and captures nothing; a nested parent that vanishes is unreadable and leaves the live row live.
#[cfg(unix)]
#[tokio::test]
async fn a_nested_document_through_a_symlink_or_an_absent_parent_is_unreadable() {
    let paths = ["docs/A.md", "notes/B.md"];
    let (handler, dir, project) = capture_handler(docs_config(&paths), true).await;
    rebind(&handler, &project, docs_config(&paths));
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("A.md"), "OUTSIDE").unwrap();
    std::os::unix::fs::symlink(&outside, project.join("docs")).unwrap();
    std::fs::create_dir_all(project.join("notes")).unwrap();
    std::fs::write(project.join("notes/B.md"), "# B\n").unwrap();
    let unreadable = count(&handler, "documents_unreadable");
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    assert_eq!(count(&handler, "documents_unreadable") - unreadable, 1);
    assert_eq!(document_identities(&store, "docs/A.md"), []);
    assert_eq!(document_identities(&store, "notes/B.md").len(), 1);

    std::fs::remove_dir_all(project.join("notes")).unwrap();
    let retired = count(&handler, "documents_retired");
    document_pass(&handler, "base-2").await;
    assert_eq!(count(&handler, "documents_unreadable") - unreadable, 3);
    assert_eq!(count(&handler, "documents_retired"), retired);
    assert_eq!(document_identities(&store, "notes/B.md").len(), 1);
}

#[tokio::test]
async fn the_stale_identity_inventory_runs_once_per_path_and_incarnation() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    let repository = commit_repository(&project);
    let sweeps = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = Arc::clone(&sweeps);
    *handler.source_capture.before_stale_sweep.lock().unwrap() = Some(Arc::new(move || {
        counted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }));
    let store = kernel_store(&handler);
    document_pass(&handler, "base-1").await;
    assert_eq!(sweeps.load(std::sync::atomic::Ordering::Relaxed), 1);
    let unchanged = count(&handler, "documents_unchanged");
    for base in ["base-2", "base-3"] {
        document_pass(&handler, base).await;
    }
    assert_eq!(count(&handler, "documents_unchanged") - unchanged, 2);
    assert_eq!(sweeps.load(std::sync::atomic::Ordering::Relaxed), 1);

    handler.source_capture.forget_memo_for_test();
    document_pass(&handler, "base-4").await;
    assert_eq!(sweeps.load(std::sync::atomic::Ordering::Relaxed), 2);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository, "1".to_owned())]
    );
}

#[tokio::test]
async fn a_project_keyed_row_beside_the_derived_row_retires_at_the_next_incarnation() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    document_pass(&handler, "base-1").await;
    let store = kernel_store(&handler);
    let project_id = identity_of(&live(&store, OccurrenceClass::RepositoryDocuments)[0])[0]
        .1
        .to_owned();
    let repository = commit_repository(&project);
    handler.source_capture.forget_memo_for_test();
    document_pass(&handler, "base-2").await;
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository.clone(), "1".to_owned())]
    );

    let edited = "# Architecture\n\nEdited.\n";
    std::fs::write(project.join("ARCHITECTURE.md"), edited).unwrap();
    let scope_id = format!("project:{project_id}");
    let publisher = crate::harness_sources::SourcePublisher {
        kernel: &store,
        domain_id: "harness-capture",
        scope_id: Some(&scope_id),
        egress: kernel::ProviderEgress::LocalOnly,
        sensitivity: kernel::Sensitivity::Sensitive,
    };
    let unit = crate::harness_sources::SourceUnit {
        class: OccurrenceClass::RepositoryDocuments,
        identity: vec![
            ("project_id", project_id.clone()),
            ("repository_id", project_id.clone()),
            ("relative_path", "ARCHITECTURE.md".to_owned()),
        ],
        revision: "2".to_owned(),
        representation: crate::harness_sources::Representation::Text,
        text: edited.to_owned(),
        role: "document".to_owned(),
        not_typed: false,
        outcome: None,
    };
    let published =
        crate::harness_sources::publish_screened(&publisher, &[unit], now_ms(), None).unwrap();
    assert!(matches!(
        published[0],
        crate::harness_sources::UnitDisposition::Published(_)
    ));
    let mut both = document_identities(&store, "ARCHITECTURE.md");
    both.sort_unstable();
    let mut expected = vec![
        (repository.clone(), "1".to_owned()),
        (project_id, "2".to_owned()),
    ];
    expected.sort_unstable();
    assert_eq!(both, expected);

    handler.source_capture.forget_memo_for_test();
    let (retired, units) = (
        count(&handler, "documents_retired"),
        count(&handler, "units_published"),
    );
    document_pass(&handler, "base-3").await;
    assert_eq!(count(&handler, "documents_retired") - retired, 1);
    assert_eq!(count(&handler, "units_published") - units, 1);
    let rows = live(&store, OccurrenceClass::RepositoryDocuments);
    assert_eq!(
        document_identities(&store, "ARCHITECTURE.md"),
        [(repository, "2".to_owned())]
    );
    assert_eq!(
        rows[0].detail.artifact_digest,
        crate::project_docs::sha256_hex(edited.as_bytes())
    );
}

/// The configuration the citation tests submit capture work under: memory
/// capture on, and source capture as given.
fn citing_config(source_capture: bool) -> DaemonConfig {
    let mut config = capture_config(source_capture);
    config.memory_auto_capture = true;
    config.model_chain = default_test_config().model_chain;
    config
}

fn bind_pi(handler: &Handler, project: &Path, config: DaemonConfig) {
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    bound.config = config;
    handler.bind_route(test_route(7), bound);
}

/// Captures `messages` as `(id, text)` user sources and submits one memory per
/// source quoting `quotes[i]`; returns the submission's state.
async fn capture_quotes(handler: &Handler, messages: &[(&str, &str)], quotes: &[&str]) -> Value {
    let submission = prepare_submission(handler, test_route(7), SESSION, messages, quotes).await;
    submit_state(handler, test_route(7), &submission).await
}

/// Captures `messages` on `route` and leases them; returns the submission
/// that answers with one memory per source quoting `quotes[i]`.
async fn prepare_submission(
    handler: &Handler,
    route: RouteHandle,
    session: &str,
    messages: &[(&str, &str)],
    quotes: &[&str],
) -> Value {
    let request = json!({"method":"memory.capture","session_id":session,"messages":messages.iter().map(|(id, text)| json!({"id":id,"role":"user","text":text})).collect::<Vec<_>>()});
    assert_eq!(
        tool_body(handler.handle_memory_capture(route, &request).await)["state"],
        "accepted"
    );
    let next =
        json!({"method":"memory.capture.next","session_id":session,"model":"custom-native/model"});
    let work = tool_body(handler.handle_native_capture_next(route, &next).await);
    assert_eq!(work["state"], "work", "{work}");
    let submission = submission_for(&work, session, quotes);
    let output: Value = serde_json::from_str(submission["output"].as_str().unwrap()).unwrap();
    assert!(
        output["decisions"].as_array().unwrap().len() >= messages.len(),
        "{output}"
    );
    submission
}

/// Answers a leased batch: each message quotes the first quote it contains,
/// and a message that contains none answers with no memory. The lease spans
/// the project's pending jobs, so a pass's auto-captured jobs may share it.
fn submission_for(work: &Value, session: &str, quotes: &[&str]) -> Value {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            let text = message["text"].as_str().unwrap();
            let memories: Vec<Value> = quotes
                .iter()
                .find(|quote| text.contains(*quote))
                .map(|quote| json!({"category":"CONFIG_VALUES","content":quote,"quote":quote,"speaker":"user"}))
                .into_iter()
                .collect();
            json!({"message_id":message["id"],"memories":memories})
        })
        .collect();
    let output = json!({"version":1,"decisions":decisions});
    json!({"method":"memory.capture.submit","session_id":session,"lease":work["lease"],"model":work["model"],"output":output.to_string()})
}

/// One committed capture decision as the Kernel stores it.
#[derive(Debug)]
struct CapturedDecision {
    decision_id: String,
    object_id: String,
    anchor_id: Option<String>,
    evidence_id: Option<String>,
    sensitivity: String,
    rationale: Value,
    events: Vec<(String, Option<String>)>,
}

fn kernel_db(dir: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open_with_flags(
        dir.join("kernel/kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
}

/// Every live capture decision keyed by the message its rationale names.
fn captured_decisions(dir: &Path) -> BTreeMap<String, CapturedDecision> {
    let db = kernel_db(dir);
    let mut statement = db
        .prepare(
            "SELECT d.decision_id,d.object_id,d.anchor_id,d.evidence_id,d.sensitivity_class,
                    d.decision_payload
             FROM decisions d JOIN object_registry r ON r.object_id=d.object_id
             WHERE r.source_id='memory_capture' AND d.invalidated_commit_seq IS NULL",
        )
        .unwrap();
    let rows: Vec<CapturedDecision> = statement
        .query_map([], |row| {
            let payload: Vec<u8> = row.get(5)?;
            let payload: Value = serde_json::from_slice(&payload).unwrap();
            Ok(CapturedDecision {
                decision_id: row.get(0)?,
                object_id: row.get(1)?,
                anchor_id: row.get(2)?,
                evidence_id: row.get(3)?,
                sensitivity: row.get(4)?,
                rationale: serde_json::from_str(payload["rationale"].as_str().unwrap()).unwrap(),
                events: Vec::new(),
            })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    rows.into_iter()
        .map(|mut decision| {
            decision.events = db
                .prepare(
                    "SELECT event_kind,evidence_id FROM decision_events
                     WHERE decision_id=?1 ORDER BY event_ordinal",
                )
                .unwrap()
                .query_map([&decision.decision_id], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            (
                decision.rationale["message"].as_str().unwrap().to_owned(),
                decision,
            )
        })
        .collect()
}

/// The oid of each anchor row, by anchor id.
fn anchor_oids(dir: &Path) -> BTreeMap<String, String> {
    kernel_db(dir)
        .prepare("SELECT anchor_id,reachable_from_oid FROM anchors")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// The evidence id of each live `messages` descriptor, by message id and block index.
fn message_evidence(store: &KernelStore) -> BTreeMap<(String, usize), String> {
    live(store, OccurrenceClass::Messages)
        .iter()
        .map(|row| {
            let identity = identity_of(row);
            let field = |name: &str| {
                identity
                    .iter()
                    .find(|(field, _)| *field == name)
                    .unwrap()
                    .1
                    .to_owned()
            };
            (
                (field("message_id"), field("block_index").parse().unwrap()),
                row.detail.evidence_id.clone(),
            )
        })
        .collect()
}

fn counter(handler: &Handler, name: &str) -> u64 {
    handler.source_capture.report(false, 0)[name]
        .as_u64()
        .unwrap()
}

/// A secret source capture refuses to retain, so its block has no descriptor.
const CITED_SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";
const CITED_SOURCES: [(&str, &str); 6] = [
    ("pi-one", "Use port 4321 for staging."),
    (
        "pi-four",
        "The build uses cargo.\nTests run on nextest.\nDeploys go to region us-west-2.\nLogs ship to the collector.",
    ),
    // Two questions: a quotation cut from one stays a fragment, since capture
    // widens a cut quotation only to sentences that are statements.
    ("pi-span", "Does the cache live in\nthe shared volume?"),
    (
        "pi-edge",
        "Are retries capped?\nDoes backoff double each time?",
    ),
    (
        "pi-first",
        concat!(
            "Rotate the key sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678.",
            "\nThe key rotates weekly."
        ),
    ),
    ("pi-absent", "The staging host is blue."),
];
const CITED_QUOTES: [&str; 6] = [
    "Use port 4321 for staging.",
    "Deploys go to region us-west-2.",
    "live in\nthe shared",
    "\nDoes backoff double",
    "The key rotates weekly.",
    "The staging host is blue.",
];

/// Publishes every source but the last as a Pi window of text items, one
/// item per `\n`-separated line, and returns the HEAD commit of the project
/// repository.
async fn publish_cited_sources(handler: &Handler, project: &Path) -> String {
    let head = crate::memory_capture::head_fixtures::repository(project, 1).remove(0);
    assert!(CITED_SOURCES[4].1.contains(CITED_SECRET));
    let rows: Vec<Value> = CITED_SOURCES[..5]
        .iter()
        .enumerate()
        .map(|(index, (id, text))| {
            let content: Vec<Value> = text
                .split('\n')
                .map(|item| json!({"type":"text","text":item}))
                .collect();
            pi_row(
                id,
                None,
                json!({"role":"user","content":content,"timestamp":1_700_000_000_000u64 + index as u64}),
            )
        })
        .collect();
    bind_pi(handler, project, capture_config(true));
    pass(handler, pi_request(&rows, "base-1")).await;
    settle(handler).await;
    bind_pi(handler, project, citing_config(true));
    head
}

/// Puts a `question` call that the user answered at `at` by typing `answer` behind the parts of `message`.
fn push_answer(message: &mut Value, part: &str, answer: &str, at: u64) {
    let id = message["info"]["id"].clone();
    message["parts"].as_array_mut().unwrap().push(json!({
        "id": part, "sessionID": SESSION, "messageID": id,
        "type": "tool", "callID": format!("call_{part}"), "tool": "question",
        "state": {
            "status": "completed",
            "input": { "questions": [{ "question": "Which port?", "options": [{ "label": "80" }] }] },
            "output": format!("User has answered your questions: \"Which port?\"=\"{answer}\". You can now continue with the user's answers in mind."),
            "metadata": { "answers": [[answer]] },
            "time": { "start": at - 1, "end": at },
        },
    }));
}

/// Puts the user's `comment` on a line, as OpenCode's app sends it, behind the parts of `message`.
fn push_comment(message: &mut Value, part: &str, comment: &str) {
    message["parts"].as_array_mut().unwrap().push(json!({
        "id": part, "type": "text", "synthetic": true,
        "text": format!("The user made the following comment regarding line 12 of deploy.sh: {comment}"),
        "metadata": { "opencodeComment": { "path": "deploy.sh", "comment": comment } },
    }));
}

/// `hours` before now, as a harness stamps it.
fn hours_ago(hours: u64) -> u64 {
    u64::try_from(crate::now_ms()).unwrap() - hours * 60 * 60 * 1_000
}

/// The window of a session that goes on holds what the user answered and commented days ago, which the plugin does not offer any more: the store takes neither, and takes the messages' own text of any age, and an answer and a comment of the last 48 hours.
#[tokio::test]
async fn an_answer_and_a_line_comment_of_more_than_48_hours_ago_are_not_retained() {
    let (handler, _dir, _project) = capture_handler(capture_config(true), true).await;
    let (old, young) = (hours_ago(49), hours_ago(47));
    let mut first = opencode_user("msg_u1", old, "see below");
    push_comment(&mut first, "prt_c1", "An old comment.");
    let mut asked = opencode_assistant_with_tools("msg_a1", young + 1_000);
    push_answer(&mut asked, "prt_q1", "An old answer.", old + 1_000);
    push_answer(&mut asked, "prt_q2", "A young answer.", young);
    let mut second = opencode_user("msg_u2", young + 2_000, "and here");
    push_comment(&mut second, "prt_c2", "A young comment.");
    let window = [first, asked, second];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;

    let rows = live(&kernel_store(&handler), OccurrenceClass::Messages);
    let mut ids: Vec<&str> = rows.iter().map(|row| identity_of(row)[3].1).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [
            "msg_a1",
            "msg_u1",
            "msg_u2",
            "opencode-line-comment#prt_c2",
            "opencode-question-answer#prt_q2#0#0",
        ]
    );
    let ids = message_ids_where_question_is_transient(&window).await;
    assert_eq!(
        ids,
        ["msg_a1", "msg_u1", "msg_u2", "opencode-line-comment#prt_c2"]
    );
}

/// The ids of the messages that a pass over `window` publishes where the user lists the question tool, whose results are left out with what the user typed into them.
async fn message_ids_where_question_is_transient(window: &[Value]) -> Vec<String> {
    let mut config = capture_config(true);
    let list = json!({ "retention": { "transient_tools": ["question"] } });
    config.transient_tools = crate::transient::TransientTools::read(Some(&list)).unwrap();
    let (handler, _dir, _project) = capture_handler(config, true).await;
    pass(&handler, transform_with(window, "base-1")).await;
    settle(&handler).await;
    let rows = live(&kernel_store(&handler), OccurrenceClass::Messages);
    let mut ids: Vec<String> = (rows.iter())
        .map(|row| identity_of(row)[3].1.to_owned())
        .collect();
    ids.sort_unstable();
    ids
}

/// What the user typed in answer to OpenCode's question tool, and their comment on a line in the app, are published under the ids the plugin offers them by: a memory of either cites its own text. The answer's text is the user's and is dated by the reply.
#[tokio::test]
async fn an_answer_and_a_line_comment_are_cited_by_the_ids_the_plugin_offers() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let answer = "Use port 4321 for staging.";
    let comment = "Retry the deploy after 90 seconds.";
    let began = hours_ago(1);
    let (answered, sent) = (began + 999, began + 2_000);
    let mut asked = opencode_assistant_with_tools("msg_a1", began + 1_000);
    push_answer(&mut asked, "prt_q", answer, answered);
    let mut commented = opencode_user("msg_u2", sent, "see below");
    push_comment(&mut commented, "prt_c", comment);
    let window = [
        opencode_user("msg_u1", began, "please run the tests"),
        asked,
        commented,
    ];
    pass(&handler, transform_with(&window, "base-1")).await;
    settle(&handler).await;

    assert_eq!(
        message_ids_where_question_is_transient(&window).await,
        ["msg_a1", "msg_u1", "msg_u2", "opencode-line-comment#prt_c"]
    );

    let store = kernel_store(&handler);
    let sources = [
        ("opencode-question-answer#prt_q#0#0", answer),
        ("opencode-line-comment#prt_c", comment),
    ];
    let kernel = kernel_db(dir.path());
    let messages = live(&store, OccurrenceClass::Messages);
    for ((id, text), revision) in sources.iter().zip([answered, sent]) {
        let row = messages
            .iter()
            .find(|row| identity_of(row)[3] == ("message_id", *id))
            .unwrap_or_else(|| panic!("{id} is published"));
        assert_eq!(bytes_of(&store, row), *text);
        assert_eq!(row.detail.revision, revision.to_string(), "{id}");
        let class: String = kernel
            .query_row(
                "SELECT source_class FROM admission_decisions WHERE subject_object_id=?1",
                [&row.object_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(class, SourceClass::ExplicitUser.as_str(), "{id}");
    }

    let evidence = message_evidence(&store);
    rebind(&handler, &project, citing_config(true));
    assert_eq!(
        capture_quotes(&handler, &sources, &[answer, comment]).await,
        "processed"
    );
    let decisions = captured_decisions(dir.path());
    for (id, _) in sources {
        let rationale = &decisions[id].rationale;
        assert_eq!(rationale["citation"], "cited", "{id}");
        assert_eq!(
            rationale["citation_evidence"],
            json!([evidence[&(id.to_owned(), 0)]]),
            "{id}"
        );
    }
}

/// AC3 (anchor), AC4, AC11, and the counters: four published messages cite
/// by `block`, `block` in the third of four items, `span`, and `first`; an
/// unpublished sibling reports `descriptor_not_found`. Every decision of a job
/// names the job's anchor at the submit-time HEAD, and no admission or class
/// differs between cited and uncited decisions.
#[tokio::test]
async fn captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head() {
    let (handler, dir, project) = capture_handler(citing_config(true), true).await;
    let head = publish_cited_sources(&handler, &project).await;
    let store = kernel_store(&handler);
    let evidence = message_evidence(&store);
    assert_eq!(
        evidence.len(),
        1 + 4 + 2 + 2 + 1,
        "the secret block has no descriptor"
    );
    assert_eq!(
        capture_quotes(&handler, &CITED_SOURCES, &CITED_QUOTES).await,
        "processed"
    );
    let decisions = captured_decisions(dir.path());
    assert_eq!(decisions.len(), 6);
    let cited = |message: &str, rule: &str, blocks: &[usize]| {
        let decision = &decisions[message];
        let expected: Vec<String> = blocks
            .iter()
            .map(|block| evidence[&(message.to_owned(), *block)].clone())
            .collect();
        assert_eq!(decision.rationale["citation"], "cited", "{message}");
        assert_eq!(decision.rationale["citation_block"], rule, "{message}");
        assert_eq!(
            decision.rationale["citation_blocks"],
            json!(blocks),
            "{message}"
        );
        assert_eq!(
            decision.rationale["citation_evidence"],
            json!(expected),
            "{message}"
        );
        assert_eq!(
            decision.events,
            expected
                .into_iter()
                .map(|id| (
                    crate::memory_capture::CITATION_EVENT_KIND.to_owned(),
                    Some(id)
                ))
                .collect::<Vec<_>>(),
            "{message}"
        );
    };
    cited("pi-one", "block", &[0]);
    cited("pi-four", "block", &[2]);
    cited("pi-span", "span", &[0, 1]);
    cited("pi-edge", "span", &[0, 1]);
    cited("pi-first", "first", &[1]);
    let absent = &decisions["pi-absent"];
    assert_eq!(absent.rationale["citation"], "descriptor_not_found");
    assert!(absent.events.is_empty());
    assert!(absent.rationale.get("citation_evidence").is_none());

    let anchors = anchor_oids(dir.path());
    assert_eq!(anchors.len(), 6, "one anchor per job");
    for decision in decisions.values() {
        assert_eq!(decision.rationale["anchor"], "anchored");
        assert_eq!(anchors[decision.anchor_id.as_ref().unwrap()], head);
        assert_eq!(decision.evidence_id, None);
        assert_eq!(decision.sensitivity, "normal");
    }
    let admissions: BTreeMap<String, (String, String, String, String, i64)> =
        kernel_db(dir.path())
            .prepare(
                "SELECT r.object_id,a.source_class,a.taint_class,a.maturity,a.effective_maturity,
                        a.elevated_support
                 FROM admission_decisions a JOIN object_registry r ON r.object_id=a.subject_object_id
                 WHERE r.source_id='memory_capture' AND r.object_kind='decision'",
            )
            .unwrap()
            .query_map([], |row| {
                Ok((
                    row.get(0)?,
                    (
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ),
                ))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
    assert_eq!(admissions.len(), 6, "{admissions:?}");
    let fragments = ["pi-span", "pi-edge"];
    let admission = |maturity: &str, elevated: i64| {
        (
            "model_inference".to_owned(),
            "assistant_inference".to_owned(),
            maturity.to_owned(),
            maturity.to_owned(),
            elevated,
        )
    };
    for (message, decision) in &decisions {
        let expected = if fragments.contains(&message.as_str()) {
            admission("candidate", 0)
        } else {
            admission("approved", 1)
        };
        assert_eq!(admissions[&decision.object_id], expected, "{message}");
    }
    let served = store
        .commit(
            kernel::CommitIntent {
                producer: "citation-test".into(),
                operation_key: "served".into(),
                request_digest: "0".repeat(64),
                actor: "test".into(),
                cause: "read".into(),
            },
            |envelope| {
                let ids: Vec<&str> = decisions
                    .values()
                    .map(|decision| decision.object_id.as_str())
                    .collect();
                let rows = envelope.served_rows_for(&ids, None)?;
                let visibility: BTreeMap<String, String> = decisions
                    .iter()
                    .map(|(message, decision)| {
                        let row = &rows[&decision.object_id];
                        (
                            message.clone(),
                            format!(
                                "{:?}/{:?}/{:?}",
                                row.visibility(Surface::AutoInject),
                                row.visibility(Surface::ExplicitSearch),
                                row.object.sensitivity
                            ),
                        )
                    })
                    .collect();
                Ok(serde_json::to_string(&visibility).unwrap())
            },
        )
        .unwrap();
    let visibility: BTreeMap<String, String> = serde_json::from_str(&served.result).unwrap();
    for (message, served) in &visibility {
        let expected = if fragments.contains(&message.as_str()) {
            "Hidden/Labeled/Normal"
        } else {
            "Visible/Visible/Normal"
        };
        assert_eq!(
            served, expected,
            "{message}: cited and uncited memories serve alike"
        );
    }

    assert_eq!(counter(&handler, "decisions_cited"), 5);
    assert_eq!(counter(&handler, "decisions_descriptor_not_found"), 1);
    assert_eq!(counter(&handler, "decisions_anchored"), 6);
    for name in [
        "decisions_source_capture_off",
        "decisions_source_id_unjoinable",
        "decisions_publish_budget_expired",
        "decisions_head_unavailable",
    ] {
        assert_eq!(counter(&handler, name), 0, "{name}");
    }
}

/// AC6, AC7, and the hashed-id reason: with source capture off no lookup
/// cites; a hashed source id reports `source_id_unjoinable`; a plain
/// directory and an unborn repository write no anchor and count
/// `head_unavailable`; a detached HEAD anchors at its commit.
#[tokio::test]
async fn misses_carry_one_closed_reason_each_and_the_counters_follow_them() {
    let hashed = format!("{}:0", "c".repeat(64));
    for (fixture, source_capture) in [
        ("plain", false),
        ("unborn", true),
        ("sha256", true),
        ("detached", true),
    ] {
        let (handler, dir, project) = capture_handler(citing_config(source_capture), true).await;
        let expected_oid = match fixture {
            "unborn" => {
                gix::init(&project).unwrap();
                None
            }
            "sha256" => {
                crate::memory_capture::head_fixtures::repository(&project, 1);
                crate::memory_capture::head_fixtures::declare_sha256(&project);
                None
            }
            "detached" => {
                let first = crate::memory_capture::head_fixtures::repository(&project, 2).remove(0);
                crate::memory_capture::head_fixtures::detach(&project, &first);
                Some(first)
            }
            _ => None,
        };
        bind_pi(&handler, &project, citing_config(source_capture));
        let sources = [
            ("native-user-1", "Use port 4321 for staging."),
            (hashed.as_str(), "Production listens on 8080."),
        ];
        let quotes = ["Use port 4321 for staging.", "Production listens on 8080."];
        assert_eq!(
            capture_quotes(&handler, &sources, &quotes).await,
            "processed",
            "{fixture}"
        );
        let decisions = captured_decisions(dir.path());
        let reason = |message: &str| decisions[message].rationale["citation"].clone();
        if source_capture {
            assert_eq!(reason("native-user-1"), "descriptor_not_found", "{fixture}");
            assert_eq!(reason(&hashed), "source_id_unjoinable", "{fixture}");
            assert_eq!(counter(&handler, "decisions_source_id_unjoinable"), 1);
        } else {
            assert_eq!(reason("native-user-1"), "source_capture_off");
            assert_eq!(reason(&hashed), "source_capture_off");
            assert_eq!(counter(&handler, "decisions_source_capture_off"), 2);
        }
        for decision in decisions.values() {
            assert!(decision.events.is_empty(), "{fixture}");
            match &expected_oid {
                Some(oid) => {
                    assert_eq!(decision.rationale["anchor"], "anchored");
                    assert_eq!(
                        &anchor_oids(dir.path())[decision.anchor_id.as_ref().unwrap()],
                        oid
                    );
                }
                None => {
                    assert_eq!(
                        decision.rationale["anchor"], "head_unavailable",
                        "{fixture}"
                    );
                    assert_eq!(decision.anchor_id, None);
                }
            }
        }
        let (anchored, unavailable) = if expected_oid.is_some() {
            (2, 0)
        } else {
            (0, 2)
        };
        assert_eq!(
            counter(&handler, "decisions_anchored"),
            anchored,
            "{fixture}"
        );
        assert_eq!(
            counter(&handler, "decisions_head_unavailable"),
            unavailable,
            "{fixture}"
        );
        if expected_oid.is_none() {
            assert!(anchor_oids(dir.path()).is_empty(), "{fixture}");
        }
    }
}

/// AC5: an output naming a source outside the batch is refused before any
/// publish, so no lookup, anchor, or decision runs for it.
#[tokio::test]
async fn an_invented_source_id_is_refused_before_any_citation_lookup() {
    let (handler, dir, project) = capture_handler(citing_config(true), true).await;
    publish_cited_sources(&handler, &project).await;
    let request = json!({"method":"memory.capture","session_id":SESSION,"messages":[{"id":"pi-one","role":"user","text":CITED_SOURCES[0].1}]});
    assert_eq!(
        tool_body(handler.handle_memory_capture(test_route(7), &request).await)["state"],
        "accepted"
    );
    let next =
        json!({"method":"memory.capture.next","session_id":SESSION,"model":"custom-native/model"});
    let work = tool_body(
        handler
            .handle_native_capture_next(test_route(7), &next)
            .await,
    );
    assert_eq!(work["state"], "work", "{work}");
    // The prompt names its sources `source_1` and on; the native id is not one of them.
    let output = json!({"version":1,"decisions":[{"message_id":"pi-one","memories":[{"category":"CONFIG_VALUES","content":"x","quote":"Use port","speaker":"user"}]}]});
    let submission = json!({"method":"memory.capture.submit","session_id":SESSION,"lease":work["lease"],"model":work["model"],"output":output.to_string()});
    assert_eq!(
        tool_body(
            handler
                .handle_native_capture_submit(test_route(7), &submission)
                .await
        )["state"],
        "processed",
        "a refused output settles its jobs as failed extractions"
    );
    let key = kernel_routes::ProjectBinding::new(&project)
        .digest()
        .to_owned();
    let status = handler
        .store()
        .unwrap()
        .memory_capture_status(&key)
        .unwrap();
    assert_eq!(status.completed, 0, "{status:?}");
    assert!(captured_decisions(dir.path()).is_empty());
    assert!(anchor_oids(dir.path()).is_empty());
    assert_eq!(counter(&handler, "decisions_anchored"), 0);
}

/// AC12: the cited message's `harness_capture` evidence survives the expiry
/// sweep past its retention deadline while the citing decision is live, and
/// retiring it is refused.
#[tokio::test]
async fn cited_capture_evidence_survives_expiry_and_refuses_retirement() {
    let (handler, dir, project) = capture_handler(citing_config(true), true).await;
    publish_cited_sources(&handler, &project).await;
    assert_eq!(
        capture_quotes(&handler, &CITED_SOURCES[..1], &CITED_QUOTES[..1]).await,
        "processed"
    );
    let decisions = captured_decisions(dir.path());
    let cited = decisions["pi-one"].events[0].1.clone().unwrap();
    let store = kernel_store(&handler);
    store.expire_harness_captures(i64::MAX / 2).unwrap();
    let db = kernel_db(dir.path());
    let (object_id, live): (String, bool) = db
        .query_row(
            "SELECT object_id,invalidated_commit_seq IS NULL FROM evidence_meta WHERE evidence_id=?1",
            [&cited],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(live, "a cited capture outlives its retention deadline");
    let refused = store
        .commit(
            kernel::CommitIntent {
                producer: "citation-test".into(),
                operation_key: "retire".into(),
                request_digest: "1".repeat(64),
                actor: "test".into(),
                cause: "retire".into(),
            },
            |envelope| Ok(envelope.retire_evidence(&object_id)?.result_json()),
        )
        .unwrap_err();
    assert_eq!(refused, kernel::KernelError::Conflict);
}

/// AC13 and the replay clause of the counters: a publish whose completion the
/// store refuses replays its receipt on the retry, leaving one anchor row per
/// job, one decision per memory, the same events, and the counters unchanged.
#[tokio::test]
async fn a_replayed_publish_adds_no_rows_and_no_counts() {
    let (handler, dir, project) = capture_handler(citing_config(true), true).await;
    publish_cited_sources(&handler, &project).await;
    let store = handler.store().unwrap();
    store
        .execute_tag_sql_for_test(
            "CREATE TRIGGER hold_plans BEFORE UPDATE ON memory_capture_jobs
             WHEN NEW.commit_seq IS NOT NULL BEGIN SELECT RAISE(ABORT,'held'); END",
        )
        .unwrap();
    assert_eq!(
        capture_quotes(&handler, &CITED_SOURCES[..2], &CITED_QUOTES[..2]).await,
        "processed"
    );
    let first = format!("{:?}", captured_decisions(dir.path()));
    let anchors = anchor_oids(dir.path());
    let cited = counter(&handler, "decisions_cited");
    assert_eq!(cited, 2);
    store
        .execute_tag_sql_for_test(
            "DROP TRIGGER hold_plans; UPDATE memory_capture_jobs SET retry_at_ms=0",
        )
        .unwrap();
    let next =
        json!({"method":"memory.capture.next","session_id":SESSION,"model":"custom-native/model"});
    assert_eq!(
        tool_body(
            handler
                .handle_native_capture_next(test_route(7), &next)
                .await
        )["state"],
        "ready"
    );
    assert_eq!(format!("{:?}", captured_decisions(dir.path())), first);
    assert_eq!(anchor_oids(dir.path()), anchors);
    assert_eq!(counter(&handler, "decisions_cited"), cited);
    assert_eq!(counter(&handler, "decisions_anchored"), 2);
}

/// The settlement key of a Pi session's source publish.
fn pi_key(project: &Path, session: &str) -> crate::harness_sources::SessionIdentity {
    crate::harness_sources::SessionIdentity {
        project_id: kernel_routes::ProjectBinding::new(project)
            .digest()
            .to_owned(),
        harness: crate::harness_sources::Harness::Pi,
        session_id: session.to_owned(),
    }
}

fn settlement(handler: &Handler, project: &Path, session: &str) -> Option<Settlement> {
    handler
        .source_capture
        .settlement_for_test(&pi_key(project, session))
}

/// Submits that armed a wait on a `Running` entry.
fn waits(handler: &Handler) -> u64 {
    handler
        .source_capture
        .settlement_waits
        .load(Ordering::Relaxed)
}

/// Polls until `waits` reaches `count`, so an assertion about a parked
/// submit runs only once it is parked.
async fn await_waits(handler: &Handler, count: u64) {
    for _ in 0..1_000 {
        if waits(handler) >= count {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no submit armed wait {count}");
}

async fn submit_state(handler: &Handler, route: RouteHandle, submission: &Value) -> Value {
    tool_body(
        handler
            .handle_native_capture_submit(route, submission)
            .await,
    )["state"]
        .clone()
}

fn spawn_submit(
    handler: &Arc<Handler>,
    route: RouteHandle,
    submission: Value,
) -> tokio::task::JoinHandle<Value> {
    let handler = Arc::clone(handler);
    tokio::spawn(async move { submit_state(&handler, route, &submission).await })
}

/// A Pi user message row; each test's sources carry their own ids, so the
/// decisions map keys stay distinct across sessions.
fn user_row(id: &str, text: &str, offset: u64) -> Value {
    pi_row(
        id,
        None,
        json!({"role":"user","content":text,"timestamp":1_700_000_000_000u64 + offset}),
    )
}

const SOURCE: (&str, &str) = ("pi-settled", "Use port 4321 for staging.");
const OTHER: (&str, &str) = ("pi-other", "Retry the deploy after 90 seconds.");

/// Parks the next source publish inside its job, before the capture commit
/// gate; returns a receiver signalled when the job parks and a sender that
/// releases it.
fn park_source_publish(handler: &Handler) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go_rx = Arc::new(Mutex::new(go_rx));
    let entered_tx = Arc::new(Mutex::new(entered_tx));
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
        entered_tx.lock().unwrap().send(()).unwrap();
        let _ = go_rx.lock().unwrap().recv();
    }));
    (entered_rx, go_tx)
}

async fn wait_parked(entered: mpsc::Receiver<()>) {
    tokio::task::spawn_blocking(move || {
        entered
            .recv_timeout(Duration::from_secs(30))
            .expect("the source job parks before it ends")
    })
    .await
    .unwrap();
}

/// A handler whose project is a one-commit repository, bound for Pi capture
/// with source capture on.
async fn settling_handler() -> (Arc<Handler>, tempfile::TempDir, PathBuf) {
    let (handler, dir, project) = capture_handler(citing_config(true), true).await;
    crate::memory_capture::head_fixtures::repository(&project, 1);
    bind_pi(&handler, &project, citing_config(true));
    (Arc::new(handler), dir, project)
}

/// Runs a pass of `SOURCE` on `SESSION` whose source job parks before the
/// gate; returns the release sender.
async fn parked_pass(handler: &Handler) -> mpsc::Sender<()> {
    let (entered, go) = park_source_publish(handler);
    pass(
        handler,
        pi_request(&[user_row(SOURCE.0, SOURCE.1, 0)], "base-1"),
    )
    .await;
    wait_parked(entered).await;
    go
}

/// AC8: a submit after the pass's publish ended arms no wait and cites.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_submit_after_the_publish_ended_arms_no_wait_and_cites() {
    let (handler, dir, project) = settling_handler().await;
    pass(
        &handler,
        pi_request(&[user_row(SOURCE.0, SOURCE.1, 0)], "base-1"),
    )
    .await;
    settle(&handler).await;
    assert_eq!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Ended {
            outcome: Count::Completed
        })
    );
    assert_eq!(
        capture_quotes(&handler, &[SOURCE], &[SOURCE.1]).await,
        "processed"
    );
    assert_eq!(waits(&handler), 0);
    assert_eq!(
        captured_decisions(dir.path())[SOURCE.0].rationale["citation"],
        "cited"
    );
}

/// AC8 and AC9 on the paused tokio clock: a submit after the publish ended
/// takes zero virtual time; a submit against a parked publish is pending one
/// millisecond before `accepted_at + 5 s`, runs no lookup, and is released
/// exactly at the deadline with `publish_budget_expired`.
#[tokio::test(start_paused = true)]
async fn on_the_paused_clock_the_wait_is_zero_when_settled_and_ends_exactly_at_the_deadline() {
    let (handler, dir, project) = settling_handler().await;
    // Each job's std budget starts from its tokio acceptance instant, which
    // the paused clock places this far past the test's real start, so a slow
    // setup cannot spend a budget before its job runs.
    tokio::time::advance(Duration::from_secs(120)).await;
    pass(
        &handler,
        pi_request(&[user_row(OTHER.0, OTHER.1, 0)], "base-0"),
    )
    .await;
    settle(&handler).await;
    let started = tokio::time::Instant::now();
    assert_eq!(
        capture_quotes(&handler, &[OTHER], &[OTHER.1]).await,
        "processed"
    );
    assert_eq!(
        tokio::time::Instant::now(),
        started,
        "no virtual time elapsed"
    );
    assert_eq!(
        captured_decisions(dir.path())[OTHER.0].rationale["citation"],
        "cited"
    );

    let publishes = handler
        .source_capture
        .citation_publishes
        .load(Ordering::Relaxed);
    let go = parked_pass(&handler).await;
    let Some(Settlement::Running { accepted_at }) = settlement(&handler, &project, SESSION) else {
        panic!("the parked job holds a Running entry");
    };
    let submission =
        prepare_submission(&handler, test_route(7), SESSION, &[SOURCE], &[SOURCE.1]).await;
    let submit = spawn_submit(&handler, test_route(7), submission);
    for _ in 0..10_000 {
        if waits(&handler) > 0 {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert_eq!(waits(&handler), 1, "the submit armed its wait");
    let deadline = accepted_at + crate::source_capture::CAPTURE_BUDGET;
    tokio::time::advance(deadline - tokio::time::Instant::now() - Duration::from_millis(1)).await;
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert!(
        !submit.is_finished(),
        "pending one millisecond before the deadline"
    );
    assert_eq!(
        handler
            .source_capture
            .citation_publishes
            .load(Ordering::Relaxed),
        publishes,
        "no lookup ran before the deadline"
    );
    tokio::time::advance(Duration::from_millis(1)).await;
    assert_eq!(submit.await.unwrap(), "processed");
    assert_eq!(tokio::time::Instant::now(), deadline);
    assert_eq!(
        handler
            .source_capture
            .citation_publishes
            .load(Ordering::Relaxed),
        publishes + 1,
        "the lookup ran after the deadline"
    );
    assert_eq!(
        captured_decisions(dir.path())[SOURCE.0].rationale["citation"],
        "publish_budget_expired"
    );
    go.send(()).unwrap();
    settle(&handler).await;
}

/// A submit that arrives while the pass's publish runs waits outside the
/// capture commit gate, runs its lookup only after the publish ends, and
/// cites the descriptor the publish wrote.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_submit_during_the_publish_waits_outside_the_gate_and_then_cites() {
    let (handler, dir, project) = settling_handler().await;
    let go = parked_pass(&handler).await;
    assert!(matches!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Running { .. })
    ));
    let submission =
        prepare_submission(&handler, test_route(7), SESSION, &[SOURCE], &[SOURCE.1]).await;
    let submit = spawn_submit(&handler, test_route(7), submission);
    await_waits(&handler, 1).await;
    assert!(
        !submit.is_finished(),
        "the submit waits on the running publish"
    );
    // The hook parks the job before the gate, so a free gate here means the
    // waiting submit holds none.
    assert!(
        handler.capture_commit_gate.try_lock().is_ok(),
        "the waiting submit holds no capture commit gate"
    );
    assert_eq!(
        handler
            .source_capture
            .citation_publishes
            .load(Ordering::Relaxed),
        0,
        "no lookup ran while the entry was Running"
    );
    assert!(captured_decisions(dir.path()).is_empty());
    go.send(()).unwrap();
    assert_eq!(submit.await.unwrap(), "processed");
    assert_eq!(
        captured_decisions(dir.path())[SOURCE.0].rationale["citation"],
        "cited"
    );
}

/// The same wait for an OpenCode session: the handoff and the submit build
/// equal settlement keys for OpenCode too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_opencode_submit_during_the_publish_waits_and_then_cites() {
    let (handler, dir, _project) = capture_handler(citing_config(true), true).await;
    let handler = Arc::new(handler);
    let (entered, go) = park_source_publish(&handler);
    let source = ("msg_oc1", "Use port 4321 for staging.");
    let window = [opencode_user(source.0, 1_700_000_000_000, source.1)];
    pass(&handler, transform_with(&window, "base-1")).await;
    wait_parked(entered).await;
    let submission =
        prepare_submission(&handler, test_route(7), SESSION, &[source], &[source.1]).await;
    let submit = spawn_submit(&handler, test_route(7), submission);
    await_waits(&handler, 1).await;
    go.send(()).unwrap();
    assert_eq!(submit.await.unwrap(), "processed");
    assert_eq!(
        captured_decisions(dir.path())[source.0].rationale["citation"],
        "cited"
    );
}

/// A lease spans the project's pending jobs: a submit on another session
/// whose batch holds this session's job waits on this session's publish and
/// cites it, while its own job reads its own refused handoff.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_submit_on_another_session_waits_on_each_job_session_it_carries() {
    let (handler, dir, project) = settling_handler().await;
    let go = parked_pass(&handler).await;
    // The parked session's own message reaches capture from its harness's plugin.
    let source = json!({"method":"memory.capture","session_id":SESSION,"messages":[{"id":SOURCE.0,"role":"user","text":SOURCE.1}]});
    assert_eq!(
        tool_body(handler.handle_memory_capture(test_route(7), &source).await)["state"],
        "accepted"
    );
    let mut other = binding_with_harness(project.to_str().unwrap(), "pi", "ses-y");
    other.config = capture_config(true);
    handler.bind_route(test_route(8), other.clone());
    let mut request = pi_request(&[user_row(OTHER.0, OTHER.1, 1)], "base-y");
    request["session_id"] = json!("ses-y");
    pass_on(&handler, test_route(8), request).await;
    assert_eq!(
        settlement(&handler, &project, "ses-y"),
        Some(Settlement::Refused)
    );
    other.config = citing_config(true);
    handler.bind_route(test_route(8), other);
    let submission = prepare_submission(
        &handler,
        test_route(8),
        "ses-y",
        &[OTHER],
        &[OTHER.1, SOURCE.1],
    )
    .await;
    let carried: Value = serde_json::from_str(submission["output"].as_str().unwrap()).unwrap();
    assert_eq!(
        carried["decisions"].as_array().unwrap().len(),
        2,
        "the batch carries the parked session's job"
    );
    let submit = spawn_submit(&handler, test_route(8), submission);
    await_waits(&handler, 1).await;
    assert!(!submit.is_finished());
    go.send(()).unwrap();
    assert_eq!(submit.await.unwrap(), "processed");
    let decisions = captured_decisions(dir.path());
    assert_eq!(decisions[SOURCE.0].rationale["citation"], "cited");
    assert_eq!(
        decisions[OTHER.0].rationale["citation"], "publish_budget_expired",
        "each job reads its own session's outcome"
    );
}

/// AC9: a publish that outlasts its budget releases the waiting submit at
/// the budget deadline measured from the handoff's acceptance; the job then
/// ends on its own budget, and a later submit settles at once on that
/// `Deadline` end.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_publish_past_its_budget_releases_the_submit_at_the_deadline() {
    let (handler, dir, project) = settling_handler().await;
    let go = parked_pass(&handler).await;
    let Some(Settlement::Running { accepted_at }) = settlement(&handler, &project, SESSION) else {
        panic!("the parked job holds a Running entry");
    };
    let submission =
        prepare_submission(&handler, test_route(7), SESSION, &[SOURCE], &[SOURCE.1]).await;
    let submit = spawn_submit(&handler, test_route(7), submission);
    await_waits(&handler, 1).await;
    assert_eq!(
        handler
            .source_capture
            .citation_publishes
            .load(Ordering::Relaxed),
        0
    );
    assert_eq!(submit.await.unwrap(), "processed");
    let waited = tokio::time::Instant::now() - accepted_at;
    assert!(
        waited >= crate::source_capture::CAPTURE_BUDGET
            && waited < crate::source_capture::CAPTURE_BUDGET + Duration::from_secs(2),
        "released at the deadline: {waited:?}"
    );
    let decision = &captured_decisions(dir.path())[SOURCE.0];
    assert_eq!(decision.rationale["citation"], "publish_budget_expired");
    assert!(decision.events.is_empty());
    assert_eq!(counter(&handler, "decisions_publish_budget_expired"), 1);
    go.send(()).unwrap();
    settle(&handler).await;
    assert_eq!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Ended {
            outcome: Count::Deadline
        }),
        "the stalled job ends on its own budget"
    );
    let started = std::time::Instant::now();
    assert_eq!(
        capture_quotes(&handler, &[OTHER], &[OTHER.1]).await,
        "processed"
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(waits(&handler), 1, "an Ended entry arms no wait");
    assert_eq!(
        captured_decisions(dir.path())[OTHER.0].rationale["citation"],
        "publish_budget_expired"
    );
}

/// AC10: a handoff refused because another session's job holds the slot
/// settles at once as `publish_budget_expired`; a hashed source id skips the
/// wait even with a `Running` entry.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_queue_full_refusal_settles_at_once_and_hashed_ids_skip_the_wait() {
    let (handler, dir, project) = settling_handler().await;
    // The parked pass captures no memory jobs, so the later batches carry
    // only their own session's jobs.
    bind_pi(&handler, &project, capture_config(true));
    let go = parked_pass(&handler).await;
    bind_pi(&handler, &project, citing_config(true));
    let mut other = binding_with_harness(project.to_str().unwrap(), "pi", "ses-y");
    other.config = capture_config(true);
    handler.bind_route(test_route(8), other.clone());
    let mut request = pi_request(&[user_row(OTHER.0, OTHER.1, 1)], "base-y");
    request["session_id"] = json!("ses-y");
    pass_on(&handler, test_route(8), request).await;
    assert_eq!(report(&handler)["refused_queue_full"], 1);
    // The refused pass composed, and read both paths of the default list.
    assert_eq!(report(&handler)["documents_refused"], 2);
    assert_eq!(
        settlement(&handler, &project, "ses-y"),
        Some(Settlement::Refused)
    );
    other.config = citing_config(true);
    handler.bind_route(test_route(8), other);
    let submission =
        prepare_submission(&handler, test_route(8), "ses-y", &[OTHER], &[OTHER.1]).await;
    let started = std::time::Instant::now();
    assert_eq!(
        submit_state(&handler, test_route(8), &submission).await,
        "processed"
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(waits(&handler), 0);
    assert_eq!(
        captured_decisions(dir.path())[OTHER.0].rationale["citation"],
        "publish_budget_expired"
    );

    let hashed = format!("{}:0", "d".repeat(64));
    let quote = "Production listens on 8080.";
    assert_eq!(
        capture_quotes(&handler, &[(hashed.as_str(), quote)], &[quote]).await,
        "processed"
    );
    assert_eq!(waits(&handler), 0, "a hashed source id arms no wait");
    assert!(matches!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Running { .. })
    ));
    assert_eq!(
        captured_decisions(dir.path())[&hashed].rationale["citation"],
        "source_id_unjoinable"
    );
    go.send(()).unwrap();
    settle(&handler).await;
}

/// Consent off arms no wait even while the session's publish runs, and the
/// decision reports `source_capture_off`; an error submit arms none either.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn consent_off_and_error_submits_arm_no_wait_while_a_publish_runs() {
    let (handler, dir, project) = settling_handler().await;
    let go = parked_pass(&handler).await;
    let submission =
        prepare_submission(&handler, test_route(7), SESSION, &[OTHER], &[OTHER.1]).await;
    let failed = json!({"method":"memory.capture.submit","session_id":SESSION,"lease":submission["lease"],"model":submission["model"],"error":"cancelled"});
    let started = std::time::Instant::now();
    assert_eq!(
        submit_state(&handler, test_route(7), &failed).await,
        "pending"
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(waits(&handler), 0, "an error submit arms no wait");

    // The failed jobs back off, so the consent-off submit captures its own.
    bind_pi(&handler, &project, citing_config(false));
    let third = ("pi-third", "Rotate the staging key every 30 days.");
    let submission =
        prepare_submission(&handler, test_route(7), SESSION, &[third], &[third.1]).await;
    let started = std::time::Instant::now();
    assert_eq!(
        submit_state(&handler, test_route(7), &submission).await,
        "processed"
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(waits(&handler), 0, "consent off arms no wait");
    assert_eq!(
        captured_decisions(dir.path())[third.0].rationale["citation"],
        "source_capture_off"
    );
    go.send(()).unwrap();
    settle(&handler).await;
}

/// A shutdown refusal on the handoff path records the session's settlement
/// as refused; the job and its `Running` entry exist only after the
/// response settles.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_settlement_is_written_after_the_response_and_a_shutdown_refusal_records_it() {
    let (handler, _dir, project) = settling_handler().await;
    let request = handler
        .test_client_prepare_request(pi_request(&[user_row(SOURCE.0, SOURCE.1, 0)], "base-1"));
    let mut outcome = handler
        .handle_transform_for_test(test_route(7), request.clone())
        .await;
    let after = outcome
        .take_after_response()
        .expect("the window is charged");
    assert!(matches!(
        handler.test_client_apply(&request, outcome),
        PreparedOutcome::Response(_)
    ));
    assert_eq!(
        settlement(&handler, &project, SESSION),
        None,
        "the response is complete before any job or entry exists"
    );
    after.run();
    settle(&handler).await;
    assert_eq!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Ended {
            outcome: Count::Completed
        })
    );

    let request =
        handler.test_client_prepare_request(pi_request(&[user_row(OTHER.0, OTHER.1, 5)], "base-2"));
    let mut outcome = handler
        .handle_transform_for_test(test_route(7), request)
        .await;
    let after = outcome
        .take_after_response()
        .expect("the window is charged");
    handler.shutdown().await.unwrap();
    after.run();
    assert_eq!(report(&handler)["refused_shutting_down"], 1);
    assert_eq!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Refused)
    );
}

/// A daemon cancel during the wait returns before the blocking hop, and a
/// dropped request future stops the same way: no decision is written, the
/// lease is released, and the jobs stay pending.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cancel_or_a_dropped_request_during_the_wait_writes_no_decision_and_releases_the_lease() {
    for cancel in [false, true] {
        let (handler, dir, project) = settling_handler().await;
        let digest = kernel_routes::ProjectBinding::new(&project)
            .digest()
            .to_owned();
        let pending = || {
            handler
                .store()
                .unwrap()
                .memory_capture_status(&digest)
                .unwrap()
                .pending
        };
        let go = parked_pass(&handler).await;
        let submission =
            prepare_submission(&handler, test_route(7), SESSION, &[SOURCE], &[SOURCE.1]).await;
        let before = pending();
        let submit = spawn_submit(&handler, test_route(7), submission);
        await_waits(&handler, 1).await;
        if cancel {
            handler.cancel.cancel();
            assert_eq!(submit.await.unwrap(), "pending");
        } else {
            submit.abort();
            assert!(submit.await.unwrap_err().is_cancelled());
        }
        assert!(captured_decisions(dir.path()).is_empty(), "cancel {cancel}");
        assert_eq!(
            handler.native_capture.lock().unwrap().reserved_for_test(),
            0
        );
        assert_eq!(pending(), before, "the jobs stay pending");
        go.send(()).unwrap();
        settle(&handler).await;
        assert!(handler.source_capture.is_idle());
        assert!(!matches!(
            settlement(&handler, &project, SESSION),
            Some(Settlement::Running { .. })
        ));
    }
}

/// Every job end leaves its entry `Ended`: a completed publish and a
/// panicking one, whose slot is idle again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_job_end_leaves_an_ended_settlement_and_an_idle_slot() {
    let (handler, _dir, project) = settling_handler().await;
    *handler.source_capture.before_publish.lock().unwrap() =
        Some(Arc::new(|| panic!("injected worker panic")));
    pass(
        &handler,
        pi_request(&[user_row(SOURCE.0, SOURCE.1, 0)], "base-1"),
    )
    .await;
    let panicked = Some(Settlement::Ended {
        outcome: Count::WorkerPanicked,
    });
    settle_panicked(&handler, || {
        settlement(&handler, &project, SESSION) == panicked
    })
    .await;
    assert!(handler.source_capture.is_idle());
    assert_eq!(settlement(&handler, &project, SESSION), panicked);
    *handler.source_capture.before_publish.lock().unwrap() = None;
    pass(
        &handler,
        pi_request(&[user_row(SOURCE.0, SOURCE.1, 1)], "base-2"),
    )
    .await;
    settle(&handler).await;
    assert_eq!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Ended {
            outcome: Count::Completed
        })
    );
}
/// A completed publish can leave a unit deferred: the entry is `Ended {
/// Completed }`, the submit arms no wait, the published unit cites, and the
/// deferred one reports `descriptor_not_found`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_completed_publish_with_a_deferred_unit_reports_descriptor_not_found() {
    let (handler, dir, project) = settling_handler().await;
    let ids: Vec<String> = (0..=MAX_SOURCE_BATCH_UNITS)
        .map(|index| format!("pi-{index:03}"))
        .collect();
    let texts: Vec<String> = (0..=MAX_SOURCE_BATCH_UNITS)
        .map(|index| format!("Deferred check {index:03} uses port {}.", 4000 + index))
        .collect();
    let rows: Vec<Value> = (0..=MAX_SOURCE_BATCH_UNITS)
        .map(|index| {
            pi_row(
                &ids[index],
                index.checked_sub(1).map(|parent| ids[parent].as_str()),
                json!({"role":"user","content":texts[index],"timestamp":1_700_000_000_000u64 + index as u64}),
            )
        })
        .collect();
    pass(&handler, pi_request(&rows, "base-1")).await;
    settle(&handler).await;
    assert_eq!(report(&handler)["units_deferred"], 1);
    assert_eq!(
        settlement(&handler, &project, SESSION),
        Some(Settlement::Ended {
            outcome: Count::Completed
        })
    );
    let (first, last) = (0, MAX_SOURCE_BATCH_UNITS);
    let sources = [
        (ids[first].as_str(), texts[first].as_str()),
        (ids[last].as_str(), texts[last].as_str()),
    ];
    let quotes = [texts[first].as_str(), texts[last].as_str()];
    assert_eq!(
        capture_quotes(&handler, &sources, &quotes).await,
        "processed"
    );
    // The pass auto-captured every message, so later leases carry the rest.
    let next =
        json!({"method":"memory.capture.next","session_id":SESSION,"model":"custom-native/model"});
    loop {
        let work = tool_body(
            handler
                .handle_native_capture_next(test_route(7), &next)
                .await,
        );
        if work["state"] != "work" {
            break;
        }
        let submission = submission_for(&work, SESSION, &quotes);
        assert_eq!(
            submit_state(&handler, test_route(7), &submission).await,
            "processed"
        );
    }
    assert_eq!(waits(&handler), 0);
    let deferred = live(&kernel_store(&handler), OccurrenceClass::Messages)
        .iter()
        .all(|row| identity_of(row)[3] != ("message_id", ids[last].as_str()));
    assert!(deferred, "the last unit is the deferred one");
    let decisions = captured_decisions(dir.path());
    assert_eq!(decisions[&ids[first]].rationale["citation"], "cited");
    assert_eq!(
        decisions[&ids[last]].rationale["citation"],
        "descriptor_not_found"
    );
}

/// [`settle`] for a job that panics, then a wait for `recorded`, the record the caller asserts next. The job frees its slot while it unwinds and leaves its settlement `Discarded`; the join that follows counts `worker_panicked` and then rewrites the settlement, so the slot is idle before either record exists.
async fn settle_panicked(handler: &Handler, recorded: impl Fn() -> bool) {
    settle(handler).await;
    for _ in 0..500 {
        if recorded() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the panicking job's end was never recorded");
}

/// A task still queued when a test drops its handler owns the Kernel's lease and releases it after a timer of its own; the restart helper's timer wait between two tries lets the one runtime thread drive that task, so the next try opens the Kernel. On the paused clock the owner's timer fires at half the helper's interval whatever the host's load, and the helper's deadline runs on the wall clock: a helper that yields once, or waits less than the hold, and then blocks leaves the owner waiting until that deadline, and the correct helper opens after one retry.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_kernel_reopen_yields_to_a_queued_task_that_holds_the_lease() {
    let (handler, dir, _project) = capture_handler(capture_config(true), true).await;
    let kernel = kernel_store(&handler);
    let owner = tokio::spawn({
        let kernel = Arc::clone(&kernel);
        async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            drop(kernel)
        }
    });
    drop((handler, kernel));
    let started = tokio::time::Instant::now();
    let _reopened = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
    assert!(owner.is_finished(), "the queued owner ran first");
    let waited = started.elapsed();
    assert!(
        (Duration::from_millis(20)..Duration::from_millis(40)).contains(&waited),
        "one retry on the paused clock, waited {waited:?}"
    );
}

/// The id that the OpenCode plugin makes for the typed line of a command that
/// runs in a subagent names no stored message, so its job arms no wait and
/// reports `source_id_unjoinable` while the session's publish runs. A native
/// id in the same session waits.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_command_lines_own_id_skips_the_wait_and_a_native_id_does_not() {
    let (handler, dir, project) = settling_handler().await;
    // The parked pass captures no memory jobs, so each later batch carries its
    // own job alone.
    rebind(&handler, &project, capture_config(true));
    let (entered, go) = park_source_publish(&handler);
    let window = [opencode_user("msg_u1", 1_700_000_000_000, SOURCE.1)];
    pass(&handler, transform_with(&window, "base-1")).await;
    wait_parked(entered).await;
    rebind(&handler, &project, citing_config(true));

    let line = "opencode-command-5a0c7b1e-7d8f-4a51-9c3e-0b1d2e3f4a5b";
    let quote = "Production listens on 8080.";
    assert_eq!(
        capture_quotes(&handler, &[(line, quote)], &[quote]).await,
        "processed"
    );
    assert_eq!(waits(&handler), 0, "the line's id arms no wait");
    assert_eq!(
        captured_decisions(dir.path())[line].rationale["citation"],
        "source_id_unjoinable"
    );

    let native = ("msg_u2", OTHER.1);
    let submission =
        prepare_submission(&handler, test_route(7), SESSION, &[native], &[native.1]).await;
    let submit = spawn_submit(&handler, test_route(7), submission);
    await_waits(&handler, 1).await;
    go.send(()).unwrap();
    assert_eq!(submit.await.unwrap(), "processed");
    settle(&handler).await;
}

/// A message that a memory quotes, and one beside it, of made-up lower-case words.
const QUOTED: (&str, &str) = ("pi-quoted", "use the made up port 4321 for staging.");
const BESIDE: (&str, &str) = ("pi-beside", "the made up build runs on a blue host.");

/// A handler whose store holds the captures of [`QUOTED`] and [`BESIDE`], both read. The test's clock is paused and set
/// ahead, so that a slow setup spends no part of the capture job's budget.
async fn two_captures() -> (
    Arc<Handler>,
    tempfile::TempDir,
    Arc<KernelStore>,
    [ArtifactHandle; 2],
) {
    let (handler, dir, _project) = settling_handler().await;
    tokio::time::advance(Duration::from_secs(120)).await;
    let rows = [
        user_row(QUOTED.0, QUOTED.1, 0),
        user_row(BESIDE.0, BESIDE.1, 1),
    ];
    pass(&handler, pi_request(&rows, "base-1")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let evidence = message_evidence(&store);
    let handles = [QUOTED, BESIDE].map(|(id, text)| {
        let handle = ArtifactHandle {
            digest: kernel::source_identity::payload_id(text.as_bytes()),
            evidence_id: evidence[&(id.to_owned(), 0)].clone(),
        };
        assert_eq!(store.read_artifact(&handle).unwrap(), text.as_bytes());
        handle
    });
    (handler, dir, store, handles)
}

/// A day past the deadline of a capture observed now.
fn past_deadline() -> i64 {
    now_ms() + crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS + 24 * 60 * 60 * 1_000
}

/// Expiry during citation, the citation first: the deadline passes, a sweep and the collector run, and the bytes that
/// the memory cites are still read, while the uncited capture of the same window is gone. It rejects a sweep that takes
/// cited evidence, and one that keeps the row and lets the collector take its object.
///
/// The claim consumer is registered behind the captures and so has passed them: the collector keeps the
/// object of a captured source that a consumer has yet to pass, or that none is registered to pass.
#[tokio::test(start_paused = true)]
async fn a_capture_cited_ahead_of_its_expiry_is_still_read_behind_the_collector() {
    let (handler, dir, store, [quoted, beside]) = two_captures().await;
    crate::claim_sources::ClaimMaterializer::register(&store, now_ms()).unwrap();
    let state = capture_quotes(&handler, &[QUOTED], &[QUOTED.1]).await;
    assert_eq!(state, "processed");
    let cited = &captured_decisions(dir.path())[QUOTED.0].events[0].1;
    assert_eq!(cited.as_ref(), Some(&quoted.evidence_id));

    let swept = store.expire_harness_captures(past_deadline()).unwrap();
    assert_eq!((swept.retired, swept.retained), (1, 1));
    let collected = store.run_staging_maintenance(past_deadline()).unwrap();
    assert_eq!(collected.artifact_gc.reclaimed_objects, 1);
    assert_eq!(store.read_artifact(&quoted).unwrap(), QUOTED.1.as_bytes());
    let gone = store.read_artifact(&beside).unwrap_err();
    assert_eq!(gone.kind(), kernel::ArtifactErrorKind::ReferenceUnavailable);
}

/// Expiry during citation, the sweep first: the memory commits uncited with the miss reason `descriptor_not_found`,
/// anchored and approved as a cited one is, and no live row cites the retired evidence. It rejects a publish that cites
/// retired evidence, and one that fails or leaves half of its rows where the capture is gone.
#[tokio::test(start_paused = true)]
async fn a_capture_that_expired_ahead_of_the_publish_is_not_cited() {
    let (handler, dir, store, [quoted, _]) = two_captures().await;
    let swept = store.expire_harness_captures(past_deadline()).unwrap();
    assert_eq!((swept.retired, swept.retained), (2, 0));
    let gone = store.read_artifact(&quoted).unwrap_err();
    assert_eq!(gone.kind(), kernel::ArtifactErrorKind::ReferenceUnavailable);
    let state = capture_quotes(&handler, &[QUOTED], &[QUOTED.1]).await;
    assert_eq!(state, "processed");
    committed_uncited(&handler, dir.path(), &quoted);
}

/// Expiry during citation, the sweep while the model reads: the capture is offered and leased, the deadline passes and
/// a sweep runs, with `collect` the collector as well, and the result arrives. The publish reads the descriptors in its
/// own commit, so the memory commits as one whose capture expired ahead of the offer. It rejects a publish that settles
/// its evidence at the lease: planted, that one stores no memory of the message. The expiry stands ahead of the submit
/// here and in the test of two captures below, so a publish that reads the descriptors at the submit, outside its own
/// commit, passes all three.
async fn a_capture_expires_under_its_lease(collect: bool) {
    let (handler, dir, store, [quoted, _]) = two_captures().await;
    let route = test_route(7);
    let submission = prepare_submission(&handler, route, SESSION, &[QUOTED], &[QUOTED.1]).await;
    let swept = store.expire_harness_captures(past_deadline()).unwrap();
    assert_eq!((swept.retired, swept.retained), (2, 0));
    if collect {
        // The collector takes the object of a captured source once a registered consumer has passed it.
        crate::claim_sources::ClaimMaterializer::register(&store, now_ms()).unwrap();
        let collected = store.run_staging_maintenance(past_deadline()).unwrap();
        assert_eq!(collected.artifact_gc.reclaimed_objects, 2);
    }
    let state = submit_state(&handler, route, &submission).await;
    assert_eq!(state, "processed");
    committed_uncited(&handler, dir.path(), &quoted);
}

#[tokio::test(start_paused = true)]
async fn a_capture_that_expired_under_its_lease_is_not_cited() {
    a_capture_expires_under_its_lease(false).await;
}

#[tokio::test(start_paused = true)]
async fn a_capture_that_was_collected_under_its_lease_is_not_cited() {
    a_capture_expires_under_its_lease(true).await;
}

/// The sweep between two messages of one lease: [`QUOTED`] is captured a wall-clock millisecond ahead of [`BESIDE`],
/// both are leased, and a sweep at the first deadline retires the first capture alone. The publish commits once for
/// each message: the one commit cites the live capture, and the other leaves the retired one uncited. It rejects a
/// publish that reads for the lease and not for the message.
#[tokio::test(start_paused = true)]
async fn of_two_captures_under_one_lease_the_expired_one_alone_is_not_cited() {
    let (handler, dir, _project) = settling_handler().await;
    tokio::time::advance(Duration::from_secs(120)).await;
    let rows = [
        user_row(QUOTED.0, QUOTED.1, 0),
        user_row(BESIDE.0, BESIDE.1, 1),
    ];
    pass(&handler, pi_request(&rows[..1], "base-1")).await;
    settle(&handler).await;
    // The wall clock dates a capture, and the paused clock does not move it.
    std::thread::sleep(Duration::from_millis(2));
    pass(&handler, pi_request(&rows, "base-2")).await;
    settle(&handler).await;
    let store = kernel_store(&handler);
    let evidence = message_evidence(&store);
    let [expired, live] = [QUOTED, BESIDE].map(|(id, _)| &evidence[&(id.to_owned(), 0)]);
    let route = test_route(7);
    let quotes = [QUOTED.1, BESIDE.1];
    let submission = prepare_submission(&handler, route, SESSION, &[QUOTED, BESIDE], &quotes).await;
    let deadline = "SELECT retain_until FROM evidence_meta WHERE evidence_id=?1";
    let deadline: i64 = kernel_db(dir.path())
        .query_row(deadline, [expired], |row| row.get(0))
        .unwrap();
    let swept = store.expire_harness_captures(deadline).unwrap();
    assert_eq!((swept.retired, swept.retained), (1, 0));
    let state = submit_state(&handler, route, &submission).await;
    assert_eq!(state, "processed");

    let decisions = captured_decisions(dir.path());
    let uncited = &decisions[QUOTED.0];
    assert_eq!(uncited.rationale["citation"], "descriptor_not_found");
    assert_eq!(uncited.events, []);
    assert_eq!(decisions[BESIDE.0].events[0].1.as_ref(), Some(live));
    assert_eq!(decisions.len(), 2);
}

/// What the store of `dir` holds of the one memory that quotes [`QUOTED`] where the capture `quoted` was retired ahead
/// of the publish: the memory, uncited, anchored and approved, and no live row that names the retired evidence.
fn committed_uncited(handler: &Handler, dir: &Path, quoted: &ArtifactHandle) {
    let decisions = captured_decisions(dir);
    assert_eq!(decisions.keys().collect::<Vec<_>>(), [QUOTED.0]);
    let memory = &decisions[QUOTED.0];
    assert_eq!(memory.rationale["citation"], "descriptor_not_found");
    assert_eq!(memory.rationale.get("citation_evidence"), None);
    assert!(anchor_oids(dir).contains_key(memory.anchor_id.as_ref().unwrap()));
    let kernel = kernel_db(dir);
    let admission = "SELECT effective_maturity,elevated_support FROM admission_decisions
                     WHERE subject_object_id=?1";
    let admission: (String, i64) = kernel
        .query_row(admission, [&memory.object_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(admission, ("approved".to_owned(), 1));
    let named = "SELECT (SELECT COUNT(*) FROM observations
                         WHERE evidence_id=?1 AND invalidated_commit_seq IS NULL)
                      + (SELECT COUNT(*) FROM decisions WHERE evidence_id=?1)
                      + (SELECT COUNT(*) FROM decision_events WHERE evidence_id=?1)
                      + (SELECT COUNT(*) FROM asserted_edges WHERE evidence_id=?1)";
    let named = kernel.query_row(named, [&quoted.evidence_id], |row| row.get(0));
    assert_eq!(named, Ok(0));
    assert_eq!(counter(handler, "decisions_descriptor_not_found"), 1);
    assert_eq!(counter(handler, "decisions_cited"), 0);
}

/// Captures each of `texts` as a user message of [`SESSION`] and returns the session's live captures.
async fn capture_texts(handler: &Handler, project: &Path, texts: &[String]) -> Vec<LiveDescriptor> {
    let message = |(index, text): (usize, &String)| {
        opencode_user(&format!("msg_{index}"), 1_700_000_000_000, text)
    };
    let window: Vec<Value> = texts.iter().enumerate().map(message).collect();
    for batch in window.chunks(MAX_SOURCE_BATCH_UNITS) {
        let end = capture_job(handler, project, SESSION, batch).await;
        assert_eq!(end, Count::Completed);
    }
    let captured = live_for_session(&kernel_store(handler), SESSION);
    assert_eq!(captured.len(), texts.len());
    captured
}

/// What a stop of the daemon behind the Kernel's step of a `session.delete` leaves of [`SESSION`]: its pages are committed, and the list of the artifacts that they named is gone with the process.
fn end_session_with_no_hand_over(store: &KernelStore, project: &Path) {
    end_session_in_pages(
        store,
        project,
        source_capture::SESSION_RETIREMENT_PAGE,
        usize::MAX,
    );
}

/// The same for at most `pages` commits, each of up to `page` captures.
fn end_session_in_pages(store: &KernelStore, project: &Path, page: usize, pages: usize) {
    let project = kernel_routes::ProjectBinding::new(project);
    let session = source_capture::CapturedSession {
        project_id: project.digest(),
        harness: "opencode",
        session_id: SESSION,
    };
    let page = NonZeroUsize::new(page).unwrap();
    let mut named = HashSet::new();
    let retired: Result<bool, kernel::KernelError> =
        source_capture::retire_session_pages(store, session, page, pages, &mut named, &mut || {
            Ok(())
        });
    assert!(retired.is_ok(), "{retired:?}");
}

/// Ends the capture `row`, its descriptor and its evidence, in a commit under `intent`.
fn end_capture(store: &KernelStore, intent: kernel::CommitIntent, row: &LiveDescriptor) {
    end_captures(store, intent, std::slice::from_ref(row));
}

/// Ends the captures `rows` in one commit under `intent`, as a page of a session's retirement ends several.
fn end_captures(store: &KernelStore, intent: kernel::CommitIntent, rows: &[LiveDescriptor]) {
    let evidence_of = |row: &LiveDescriptor| {
        let evidence = store.preview(Instant::now() + Duration::from_secs(5), |preview| {
            preview.source_descriptor_evidence(&row.object_id)
        });
        evidence.unwrap().1.unwrap().1
    };
    let evidence: std::collections::BTreeSet<_> = rows.iter().map(evidence_of).collect();
    let descriptors: Vec<String> = rows.iter().map(|row| row.object_id.clone()).collect();
    let ended = store.commit(intent, |envelope| {
        crate::harness_sources::retire_descriptors(envelope, &descriptors)?;
        for evidence in &evidence {
            envelope.retire_evidence(evidence)?;
        }
        Ok(String::new())
    });
    ended.unwrap();
}

/// Holds the artifact `digest` by a live reservation, as an ingest of the same bytes that is under way does.
fn reserve(raw: &rusqlite::Connection, store: &KernelStore, digest: &str) {
    reserve_until(raw, store, digest, now_ms() + 24 * 60 * 60 * 1_000);
}

/// The same with a lease that ends at `until`.
fn reserve_until(raw: &rusqlite::Connection, store: &KernelStore, digest: &str, until: i64) {
    raw.execute(
        "INSERT INTO artifact_ingestion_reservations(
             reservation_id,artifact_digest,artifact_reference,state,writer_epoch,created_at,heartbeat_at,lease_expires_at)
         VALUES (?1,?1,?1,'Live',?2,0,0,?3)",
        rusqlite::params![digest, store.lease_epoch() as i64, until],
    )
    .unwrap();
}

/// Holds the evidence of `row` by a pin that ends at `until`, as a backup's is.
fn pin_until(
    raw: &rusqlite::Connection,
    store: &KernelStore,
    id: &str,
    row: &LiveDescriptor,
    until: i64,
) {
    raw.execute(
        "INSERT INTO capture_pins(capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,created_at,expires_at)
         VALUES (?1,'backup','test',1,?2,?2,0,?3)",
        rusqlite::params![id, store.lease_epoch() as i64, until],
    )
    .unwrap();
    raw.execute(
        "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id,expires_at) VALUES (?1,?2,?3)",
        rusqlite::params![id, row.detail.evidence_id, until],
    )
    .unwrap();
}

/// One pass of the maintenance loop, which these handlers do not run, and whether it asks for the next one early.
fn maintain(handler: &Handler) -> bool {
    sweep(&handler.store().unwrap(), &kernel_store(handler))
}

fn sweep(memory: &MemoryStore, kernel: &KernelStore) -> bool {
    sweep_at(memory, kernel, now_ms())
}

/// One pass whose time is `now`.
fn sweep_at(memory: &MemoryStore, kernel: &KernelStore, now: i64) -> bool {
    let pass = crate::memory_reviewer::lifecycle::sweep_and_sample(
        memory,
        Some(kernel),
        now,
        None,
        &|| false,
    )
    .unwrap();
    assert!(pass.healthy);
    pass.advanced
}

/// Asserts that the pass just made took a file of `rows` at least, and that all of them are gone, behind as many more passes as each takes one at least. A pass ends behind a file that took two seconds, as a loaded machine makes one, and leaves the others to the next pass.
fn gone_behind_the_pass(
    memory: &MemoryStore,
    kernel: &KernelStore,
    dir: &Path,
    rows: &[LiveDescriptor],
) {
    let mut before = rows.len();
    loop {
        let stands = stand(dir, rows);
        let left = stands.into_iter().filter(|stands| *stands).count();
        assert!(left < before, "a pass took none of {before} files");
        if left == 0 {
            return;
        }
        before = left;
        sweep(memory, kernel);
    }
}

/// Makes passes until the files of `rows` stand as `stands` says, and asserts that they come to within as many passes as files of `rows` stood, which are all that the store owes. `pass` makes one and returns whether it said that it took a file. Behind each pass every file that `stands` keeps stands, and a pass behind which fewer stand said so. A pass ends behind a file that took two seconds, as a loaded machine makes one, and puts a file that is kept behind the others: it looks at one file at least, so which pass takes a file that was let go is not a test's to say below that bound.
fn stand_behind_passes(
    mut pass: impl FnMut() -> bool,
    dir: &Path,
    rows: &[LiveDescriptor],
    stands: &[bool],
) {
    let mut before = stand(dir, rows);
    for _ in 0..before.iter().filter(|stands| **stands).count() {
        let took = pass();
        let now = stand(dir, rows);
        let kept = now.iter().zip(stands).all(|(now, kept)| *now || !*kept);
        assert!(kept, "a pass took a file that something keeps: {now:?}");
        assert!(took || now == before, "a pass took a file unsaid");
        before = now;
        if before == stands {
            return;
        }
    }
    panic!("the passes left {before:?}");
}

/// The pass's last step alone: how many artifacts it asked the collector for, and how many went.
fn ask_again(store: &KernelStore) -> (usize, usize) {
    ask_until(store, &|| false)
}

fn ask_until(store: &KernelStore, cancelled: &dyn Fn() -> bool) -> (usize, usize) {
    let ended_by = &crate::memory_reviewer::lifecycle::ENDED_BY;
    store.reclaim_ended(ended_by, now_ms(), cancelled).unwrap()
}

/// Asks, pass by pass, until `files` are asked for or a pass asks for none, and returns the sums of the asks and of the files that went. A pass ends behind a file that took two seconds, as a loaded machine makes one, so how many passes a count takes is not a test's to say. A pass that asks for more than are left of `files` shows in the sum.
fn ask_for(store: &KernelStore, files: usize) -> (usize, usize) {
    let (mut asked, mut went) = (0, 0);
    while asked < files {
        let pass = ask_again(store);
        asked += pass.0;
        went += pass.1;
        if pass.0 == 0 {
            break;
        }
    }
    (asked, went)
}

/// Which of the files of `rows` stand.
fn stand(dir: &Path, rows: &[LiveDescriptor]) -> Vec<bool> {
    let stands = |row| object_of(dir, row).exists();
    rows.iter().map(stands).collect()
}

/// `count` made-up texts, each of its own bytes.
fn made_up(count: usize) -> Vec<String> {
    let text = |index| format!("made-up line {index} of a session");
    (0..count).map(text).collect()
}

/// A delete whose process ended behind the Kernel's step: the delete sent again answers `ok` and leaves the files, since it names no artifact of evidence that has ended, and one pass takes them ([`gone_behind_the_pass`]). Behind it the same bytes are captured again and read. It rejects a pass that asks for nothing, a delete that owns the owed hand-overs too, and a pass that leaves a tombstone or a digest that no ingest takes.
#[tokio::test]
async fn a_pass_takes_the_files_that_a_stopped_delete_left() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let texts = made_up(2);
    let captured = capture_texts(&handler, &project, &texts).await;
    consumers_have_passed(&store);
    end_session_with_no_hand_over(&store, &project);
    assert_eq!(evidence_is_live(&store, &captured), [false, false]);

    let retried = delete_session(&handler, SESSION).await;
    assert_eq!(retried["ok"], true, "{retried}");
    assert_eq!(stand(dir.path(), &captured), [true, true]);
    maintain(&handler);
    gone_behind_the_pass(&handler.store().unwrap(), &store, dir.path(), &captured);
    assert_eq!(evidence_is_live(&store, &captured), [false, false]);

    let again = [
        opencode_user("msg_again_0", 1_700_000_001_000, &texts[0]),
        opencode_user("msg_again_1", 1_700_000_001_000, &texts[1]),
    ];
    let end = capture_job(&handler, &project, SESSION, &again).await;
    assert_eq!(end, Count::Completed);
    let again = live_for_session(&store, SESSION);
    let bytes: HashSet<String> = again.iter().map(|row| bytes_of(&store, row)).collect();
    assert_eq!(bytes, HashSet::from_iter(texts));
    maintain(&handler);
    assert_eq!(evidence_is_live(&store, &again), [true, true]);
}

/// Each thing for which the collector keeps an artifact keeps the file of an ended capture through a pass, and a pass behind its end takes the file: that no consumer is registered, a live capture of the same bytes in another session and workspace, a pin, and a reservation. The live capture is read whole meanwhile. A file that was let go is gone within as many passes as files stand ([`stand_behind_passes`]). A pin that ends within the hour and a lease that ends within three keep their files too, each the one file that a store of its own owes, so that each pass named here looks at it: through a pass now and one a minute ahead of the hold's end the file stands. A pass an hour behind the pin's end takes its file, since its collection ends the pin and its step asks behind that, and a pass an hour behind the lease's end takes its file, since the collector reads the lease against the time of the pass. It rejects a pass that decides by itself, one that forgets what the collector kept, one that asks ahead of its own collection, and one that hands the collector another time than its own.
#[tokio::test]
async fn a_pass_leaves_what_the_collector_keeps_until_it_lets_go() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let texts = made_up(4);
    let mut captured = capture_texts(&handler, &project, &texts).await;
    captured.sort_by_key(|row| bytes_of(&store, row));
    let elsewhere = tempfile::tempdir().unwrap();
    let mut twin = opencode_user("msg_twin", 1_700_000_000_000, &texts[1]);
    twin["info"]["sessionID"] = json!("ses_other");
    let end = capture_job(&handler, elsewhere.path(), "ses_other", &[twin]).await;
    assert_eq!(end, Count::Completed);
    let twin = live_for_session(&store, "ses_other");
    let raw = rusqlite::Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
    let hour = 60 * 60 * 1_000;
    pin_until(&raw, &store, "pin", &captured[2], now_ms() + 24 * hour);
    reserve(&raw, &store, &captured[3].detail.artifact_digest);
    end_session_with_no_hand_over(&store, &project);

    // A pass that asked and took nothing earns no early next one.
    assert!(!maintain(&handler));
    assert_eq!(stand(dir.path(), &captured), [true; 4], "no consumer");
    consumers_have_passed(&store);
    // The pass that takes a file earns an early next one.
    let pass = || maintain(&handler);
    stand_behind_passes(pass, dir.path(), &captured, &[false, true, true, true]);
    assert_eq!(evidence_is_live(&store, &captured), [false; 4]);
    assert_eq!(evidence_is_live(&store, &twin), [true]);

    store.release_capture_pin("pin", now_ms()).unwrap();
    stand_behind_passes(pass, dir.path(), &captured, &[false, true, false, true]);
    raw.execute("DELETE FROM artifact_ingestion_reservations", [])
        .unwrap();
    stand_behind_passes(pass, dir.path(), &captured, &[false, true, false, false]);
    // What live evidence keeps is not asked for, so it costs no write transaction.
    assert_eq!(ask_again(&store), (0, 0));
    end_capture(&store, kernel_route_fixtures::intent("twin-ends"), &twin[0]);
    stand_behind_passes(pass, dir.path(), &captured, &[false; 4]);

    for (held, pinned) in [(hour, true), (3 * hour, false)] {
        let (handler, dir, project) = capture_handler(capture_config(true), true).await;
        let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
        let captured = capture_texts(&handler, &project, &made_up(1)).await;
        consumers_have_passed(&store);
        let raw = rusqlite::Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
        let ends = now_ms() + held;
        if pinned {
            pin_until(&raw, &store, "pin of an hour", &captured[0], ends);
        } else {
            reserve_until(&raw, &store, &captured[0].detail.artifact_digest, ends);
        }
        end_session_with_no_hand_over(&store, &project);
        for at in [now_ms(), ends - 60_000] {
            sweep_at(&memory, &store, at);
            assert_eq!(stand(dir.path(), &captured), [true], "pinned: {pinned}");
        }
        // No clock of the collection's own takes the file: 14 days from the end of a pin.
        sweep_at(&memory, &store, ends + hour);
        gone_behind_the_pass(&memory, &store, dir.path(), &captured);
    }
}

/// With more owed files than one page, a pass asks for one page and the next one goes on, also behind a pass that was cancelled. Behind an artifact that waited out a lock of another connection it ends, and the artifact is asked for again. With nothing owed the step takes no write transaction: it ends under that same lock with nothing asked for. It reads on from where it stood: a file put back under an ended capture, of the first commit that the walk read or of the last, is asked for by a restarted daemon alone, which walks the log anew. A count of asks is summed over the passes that it took ([`ask_for`]). It rejects a pass that takes everything, one that waits anew for each artifact, a walk that sees no commit behind its start or reads on ahead of files that no pass has looked at, one that reads the whole history each time, and one that reads its last commit again.
#[tokio::test]
async fn a_pass_asks_for_one_page_and_reads_on_from_where_it_stood() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let page = 128;
    let mut captured = capture_texts(&handler, &project, &made_up(page + 5)).await;
    // The order in which the delete's two commits end them.
    captured.sort_by_key(|row| (row.created_commit_seq, row.object_id.clone()));
    consumers_have_passed(&store);
    // The daemon ran ahead of the delete, so its walk reads the delete's commits from there upward.
    assert_eq!(ask_again(&store), (0, 0));
    end_session_with_no_hand_over(&store, &project);
    let left = || {
        let stands = stand(dir.path(), &captured);
        stands.into_iter().filter(|stands| *stands).count()
    };

    assert_eq!((ask_until(&store, &|| true), left()), ((0, 0), page + 5));
    // The page that the cancelled pass found, and no file of the next: no page is read ahead of files that no pass has looked at.
    assert_eq!((ask_for(&store, page), left()), ((page, page), 5));
    assert!(!stand(dir.path(), &captured[..page]).contains(&true));
    let raw = rusqlite::Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
    raw.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert_eq!((ask_again(&store), left()), ((1, 0), 5));
    raw.execute_batch("ROLLBACK").unwrap();
    assert_eq!((ask_for(&store, 5), left()), ((5, 5), 0));

    let tip = store.tip().unwrap();
    raw.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert_eq!(ask_again(&store), (0, 0));
    raw.execute_batch("ROLLBACK").unwrap();
    assert_eq!(store.tip().unwrap(), tip);

    // A file of the delete's first commit and one of its last, which is the last commit that the walk read.
    for back in [&captured[0], &captured[page + 4]] {
        std::fs::write(object_of(dir.path(), back), "put back").unwrap();
    }
    assert_eq!((ask_again(&store), left()), ((0, 0), 2));
    drop((raw, store, handler));
    let store = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
    assert_eq!((ask_for(&store, 2), left()), ((2, 2), 0));
}

/// Lays `count` commits behind the tip of the Kernel in `dir`, recorded at `at`, that ended nothing.
fn later_commits(dir: &Path, count: i64, at: i64) {
    let raw = rusqlite::Connection::open(dir.join("kernel/kernel.sqlite")).unwrap();
    raw.execute(
        "INSERT INTO commit_log(
             transaction_id,writer_epoch,producer,operation_key,request_digest,recorded_at,actor,cause)
         WITH RECURSIVE later(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM later WHERE n<?2)
         SELECT 'later-'||n,1,'later','later-'||n,'later',?1,'test','later' FROM later",
        [at, count],
    )
    .unwrap();
}

/// A restarted daemon walks the commit log down from its tip, one page a pass, to the first commit. Behind 5,000 later commits the first pass does not reach the delete, and the second does and takes a file of it ([`gone_behind_the_pass`]). Later commits that a clock which stood wrong stamped more than a year ago hide it no more than recent ones do. It rejects a walk with no page, one that stops behind its first page, and one that a commit's time ends.
#[tokio::test]
async fn a_restarted_walk_goes_down_a_page_a_pass_to_the_first_commit() {
    let year = 400 * 24 * 60 * 60 * 1_000;
    for (age, later, passes) in [(0, 5_000, 2), (year, 5_000, 2), (year, 1, 1)] {
        let (handler, dir, project) = capture_handler(capture_config(true), true).await;
        let (memory, store) = (handler.store().unwrap(), kernel_store(&handler));
        let captured = capture_texts(&handler, &project, &made_up(2)).await;
        consumers_have_passed(&store);
        end_session_with_no_hand_over(&store, &project);
        drop((store, handler));
        later_commits(dir.path(), later, now_ms() - age);
        let store = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
        for pass in 1..=passes {
            assert_eq!(
                stand(dir.path(), &captured),
                [true, true],
                "ahead of pass {pass}"
            );
            sweep(&memory, &store);
        }
        gone_behind_the_pass(&memory, &store, dir.path(), &captured);
    }
}

/// Where the collector keeps more files than the 1,024 that the store remembers between passes, each file among them that nothing keeps goes all the same, and the kept ones go once they are let go. The delete's first commit, the last that a walk comes to, ends 1,210 captures, more than the store remembers, of which nothing keeps the last 80. The other four end 110 each, with every eleventh file free. Then each hundredth kept file is let go beside the others, and at the end all are. It rejects a full list that drops what it does not hold, a list that drops a file which no pass has looked at or counts it as looked at, and a list whose places the same files keep.
#[tokio::test]
async fn no_file_is_lost_among_more_kept_ones_than_the_store_remembers() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let mut captured = capture_texts(&handler, &project, &made_up(1_650)).await;
    // The order in which the delete's commits end them.
    captured[..1_210].sort_by_key(|row| (row.created_commit_seq, row.object_id.clone()));
    captured[1_210..].sort_by_key(|row| (row.created_commit_seq, row.object_id.clone()));
    consumers_have_passed(&store);
    let mut raw = rusqlite::Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
    let held = |index: usize| match index {
        0..1_210 => index < 1_130,
        _ => !index.is_multiple_of(11),
    };
    let mut kept: Vec<bool> = (0..captured.len()).map(held).collect();
    let holds = raw.transaction().unwrap();
    for (row, _) in captured.iter().zip(&kept).filter(|(_, held)| **held) {
        reserve(&holds, &store, &row.detail.artifact_digest);
    }
    holds.commit().unwrap();
    end_session_in_pages(&store, &project, 1_210, 1);
    end_session_in_pages(&store, &project, 110, usize::MAX);

    // Each file is looked at once in about 13 passes of a page, and in 1,650 where each pass ends behind its first file. A round of asks ends where the files stand as `kept` says, and at the asks of 50 pages, with a pass that asks for none counted as one.
    let ask_on = |kept: &[bool]| {
        let (mut asked, mut stands) = (0, stand(dir.path(), &captured));
        while stands != kept && asked < 50 * 128 {
            let pass = ask_again(&store);
            assert!(pass.0 <= 128);
            asked += pass.0.max(1);
            if pass.1 > 0 {
                stands = stand(dir.path(), &captured);
            }
        }
        assert!(stands == kept, "behind {asked} asks");
    };
    ask_on(&kept);

    let let_go = "DELETE FROM artifact_ingestion_reservations WHERE artifact_digest=?1";
    for index in (0..captured.len()).step_by(100) {
        raw.execute(let_go, [&captured[index].detail.artifact_digest])
            .unwrap();
        kept[index] = false;
    }
    ask_on(&kept);

    raw.execute("DELETE FROM artifact_ingestion_reservations", [])
        .unwrap();
    ask_on(&[false; 1_650]);
}

/// Each text of several deleted sessions takes one place, whether a pass has it already or finds it twice: the first text ended in one session ahead of a pass and in two behind it, the second in those two alone, and no consumer is registered. A third text that a user and an assistant of one session both said stands under two captures, which one commit ends as a page of the session's delete does, and takes one place too. It rejects a kept file that takes a place for each delete that named it, and one that takes a place for each capture of its bytes that a commit ended.
#[tokio::test]
async fn one_text_of_several_deleted_sessions_is_asked_for_once() {
    let (handler, _dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let sessions = [("ses_one", 1), ("ses_two", 2), ("ses_three", 2)];
    for (session, texts) in sessions {
        let message = |index: usize| {
            let text = format!("shared made-up text {index}");
            let mut message = opencode_user(&format!("msg_{index}"), 1_700_000_000_000, &text);
            message["info"]["sessionID"] = json!(session);
            message
        };
        let window: Vec<Value> = (0..texts).map(message).collect();
        let end = capture_job(&handler, &project, session, &window).await;
        assert_eq!(end, Count::Completed);
    }
    let said = |id: &str, role: &str| {
        let mut message = opencode_user(id, 1_700_000_000_000, "made-up text that both said");
        message["info"]["sessionID"] = json!("ses_both");
        message["info"]["role"] = json!(role);
        message["info"]["time"]["completed"] = json!(1_700_000_000_010_u64);
        message
    };
    let both = [said("msg_asked", "user"), said("msg_answered", "assistant")];
    let end = capture_job(&handler, &project, "ses_both", &both).await;
    assert_eq!(end, Count::Completed);
    let end = |(session, _): (&str, usize)| {
        for (index, row) in live_for_session(&store, session).iter().enumerate() {
            let key = format!("source-session-retire:{session}-{index}");
            let mut page = kernel_route_fixtures::intent(&key);
            page.producer = "eidnara-daemon/source-capture".to_owned();
            end_capture(&store, page, row);
        }
    };
    end(sessions[0]);
    assert_eq!(ask_again(&store), (0, 0), "a live capture keeps it");
    end(sessions[1]);
    end(sessions[2]);
    let both = live_for_session(&store, "ses_both");
    let digests: HashSet<&str> = (both.iter())
        .map(|row| row.detail.artifact_digest.as_str())
        .collect();
    let evidence: HashSet<&str> = (both.iter())
        .map(|row| row.detail.evidence_id.as_str())
        .collect();
    assert_eq!((evidence.len(), digests.len()), (2, 1));
    let mut page = kernel_route_fixtures::intent("source-session-retire:ses_both");
    page.producer = "eidnara-daemon/source-capture".to_owned();
    end_captures(&store, page, &both);
    // Three places, whose asks are summed over the passes that they took.
    assert_eq!(ask_for(&store, 3), (3, 0));
}

/// An entry at a file's path that is no file, and a shard that cannot be read, are neither taken nor forgotten: no ask is made for them, a capture of other bytes is stored meanwhile, and each file goes behind its repair in the same open store: the one in the shard within two passes, since the directory in the other file's place may come first and a pass may end behind it, and the other with the pass behind the repair of its place. It rejects a step that drops what it cannot look at, and one whose failed unlink refuses every later capture.
#[tokio::test]
async fn a_file_that_cannot_be_looked_at_waits_for_the_repair() {
    use std::os::unix::fs::PermissionsExt as _;
    // Root reads a shard of mode 0o000, so as root the file would be looked at and taken.
    if rustix::process::geteuid().is_root() {
        return;
    }
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let captured = capture_texts(&handler, &project, &made_up(2)).await;
    consumers_have_passed(&store);
    end_session_with_no_hand_over(&store, &project);
    drop((store, handler));
    // A store that opens anew holds no descriptor of a shard yet.
    let store = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
    let [irregular, unread] = [0, 1].map(|index| object_of(dir.path(), &captured[index]));
    let aside = dir.path().join("aside");
    std::fs::rename(&irregular, &aside).unwrap();
    std::fs::create_dir(&irregular).unwrap();
    let mode = |mode| {
        let mode = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(unread.parent().unwrap(), mode).unwrap();
    };
    mode(0o000);
    for _ in 0..2 {
        assert_eq!(ask_again(&store), (0, 0));
    }
    let other =
        kernel_route_fixtures::ingest_request("other", b"other", kernel::Sensitivity::Normal);
    let other = kernel::ArtifactIngestRequest {
        domain_id: "harness-capture".to_owned(),
        ..other
    };
    store.ingest_artifact(other).unwrap();

    mode(0o700);
    // The directory may come first, and a pass may end behind it.
    let (mut asked, mut went) = (0, 0);
    let mut pass = || {
        let pass = ask_again(&store);
        (asked, went) = (asked + pass.0, went + pass.1);
        pass.1 > 0
    };
    stand_behind_passes(&mut pass, dir.path(), &captured, &[true, false]);
    std::fs::remove_dir(&irregular).unwrap();
    std::fs::rename(&aside, &irregular).unwrap();
    stand_behind_passes(&mut pass, dir.path(), &captured, &[false, false]);
    assert_eq!((asked, went), (2, 2));
}

/// A shutdown that comes behind the first of three files ends the pass there. It rejects a pass that keeps the signal from its last step.
#[tokio::test]
async fn a_shutdown_ends_a_pass_between_two_files() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let captured = capture_texts(&handler, &project, &made_up(3)).await;
    consumers_have_passed(&store);
    end_session_with_no_hand_over(&store, &project);
    let left = || {
        let stands = stand(dir.path(), &captured);
        stands.into_iter().filter(|stands| *stands).count()
    };
    let memory = handler.store().unwrap();
    let is_shutdown = || left() < 3;
    let pass = crate::memory_reviewer::lifecycle::sweep_and_sample(
        &memory,
        Some(&store),
        now_ms(),
        None,
        &is_shutdown,
    );
    assert_eq!((pass, left()), (None, 2));
}

/// A delete that stands far below the tip of a restarted daemon loses its files to the pass, though another session's delete comes ahead of each pass, until they are gone: of 130 captures, two more than the older delete's files, since a pass looks at one file at least. Nothing keeps the file of the first of those: the pass behind its end takes it first, ahead of the older files that the walk from the start comes to in the same pass. Something keeps the files of the others. It rejects a page that puts off a full delete for as long as a newer file takes one of its places, and a walk from the start that comes ahead of the commits since the last pass.
#[tokio::test]
async fn an_older_delete_is_reached_beside_a_newer_one_ahead_of_each_pass() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let older = capture_texts(&handler, &project, &made_up(128)).await;
    let message = |index: usize| {
        let text = format!("newer made-up line {index}");
        let mut message = opencode_user(&format!("msg_{index}"), 1_700_000_000_000, &text);
        message["info"]["sessionID"] = json!("ses_newer");
        message
    };
    let window: Vec<Value> = (0..130).map(message).collect();
    for batch in window.chunks(MAX_SOURCE_BATCH_UNITS) {
        let end = capture_job(&handler, &project, "ses_newer", batch).await;
        assert_eq!(end, Count::Completed);
    }
    let newer = live_for_session(&store, "ses_newer");
    assert_eq!(newer.len(), 130);
    consumers_have_passed(&store);
    end_session_with_no_hand_over(&store, &project);
    drop((store, handler));
    later_commits(dir.path(), 5_000, now_ms());
    let store = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
    let raw = rusqlite::Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
    for (index, row) in newer.iter().enumerate() {
        if index > 0 {
            reserve(&raw, &store, &row.detail.artifact_digest);
        }
        ask_again(&store);
        if index == 1 {
            let first = stand(dir.path(), &newer[..1]);
            assert_eq!(first, [false], "the pass behind its end");
        }
        let mut page = kernel_route_fixtures::intent(&format!("source-session-retire:{index}"));
        page.producer = "eidnara-daemon/source-capture".to_owned();
        end_capture(&store, page, row);
        // On an idle machine the older files are gone behind the third pass; the fourth looks at the kept newer files alone.
        if index >= 3 && !stand(dir.path(), &older).contains(&true) {
            break;
        }
    }
    assert!(!stand(dir.path(), &older).contains(&true));
    assert_eq!(stand(dir.path(), &newer[..1]), [false]);
    assert!(!stand(dir.path(), &newer[1..]).contains(&false));
}

/// The files that commits ended count against the rows of a pass, also where they are gone. Behind 3,900 later commits and 256 captures whose files the delete took, the first pass of a restarted daemon does not reach the retirement below them, and the second does. It rejects a page that counts commits alone.
#[tokio::test]
async fn the_ended_files_count_against_the_rows_of_a_pass() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let captured = capture_texts(&handler, &project, &made_up(1)).await;
    consumers_have_passed(&store);
    end_session_with_no_hand_over(&store, &project);
    let text = |index| {
        opencode_user(
            &format!("msg_later_{index}"),
            1_700_000_001_000,
            &format!("later line {index}"),
        )
    };
    let later: Vec<Value> = (0..256).map(text).collect();
    for batch in later.chunks(MAX_SOURCE_BATCH_UNITS) {
        assert_eq!(
            capture_job(&handler, &project, SESSION, batch).await,
            Count::Completed
        );
    }
    let tip = store.tip().unwrap();
    store.acknowledge_outbox("passed", tip, 1).unwrap();
    // The delete hands over its own files alone.
    assert_eq!(delete_session(&handler, SESSION).await["ok"], true);
    assert_eq!(stand(dir.path(), &captured), [true]);
    drop((store, handler));
    later_commits(dir.path(), 3_900, now_ms());
    let store = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
    assert_eq!(ask_again(&store), (0, 0));
    assert_eq!(ask_again(&store), (1, 1));
}

/// A pass takes the file of a capture that the retirement of an erased record ended, and leaves those that a commit under another key of the same producer, whose kind only begins the same way, or under the claims' key of another producer, ended to the collector's own clocks. It rejects a pass that asks for the ends of session deletes alone, and one that asks for every end.
#[tokio::test]
async fn a_pass_takes_the_file_of_a_capture_that_an_erase_ended() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let captured = capture_texts(&handler, &project, &made_up(3)).await;
    consumers_have_passed(&store);
    let mut erase = kernel_route_fixtures::intent("claims:7@9");
    erase.producer = "eidnara-daemon/kernel-erase".to_owned();
    let mut other = kernel_route_fixtures::intent("claims-audit:7@9");
    other.producer.clone_from(&erase.producer);
    let another = kernel_route_fixtures::intent("claims:8@9");
    end_capture(&store, erase, &captured[0]);
    end_capture(&store, other, &captured[1]);
    end_capture(&store, another, &captured[2]);
    maintain(&handler);
    assert_eq!(stand(dir.path(), &captured), [false, true, true]);
}

/// Behind a restore of the store the walk starts anew, since the restored history gives out the same commit numbers again. It rejects a place in the log that outlives the history it was read in.
#[tokio::test]
async fn a_walk_starts_anew_behind_a_restore() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let captured = capture_texts(&handler, &project, &made_up(1)).await;
    consumers_have_passed(&store);
    let backups = tempfile::tempdir().unwrap();
    let owner_only = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    std::fs::set_permissions(backups.path(), owner_only).unwrap();
    let request = kernel::BackupRequest {
        destination_directory: backups.path().to_path_buf(),
        deadline: Instant::now() + Duration::from_secs(30),
        capture_pin_expires_at: None,
    };
    let backup = store.backup(request).unwrap();
    for step in ["one", "two", "three"] {
        let later = kernel_route_fixtures::intent(step);
        store.commit(later, |_| Ok(String::new())).unwrap();
    }
    assert_eq!(ask_again(&store), (0, 0));
    store.restore(&backup.destination_path).unwrap();
    end_session_with_no_hand_over(&store, &project);
    // The restored history holds the backup's own pin on the capture, so the file is asked for and stays.
    assert_eq!(ask_again(&store), (1, 0));
    assert_eq!(stand(dir.path(), &captured), [true]);
}

/// A store whose fence another opener has raised takes no file by a pass: the collector refuses it as it refuses a collection there, and the file is asked for and stays. Ahead of the raised fence the same pass takes the file beside it that nothing keeps, so the look that follows would see a file go. It rejects a pass that unlinks by itself behind checks of its own, and one whose ask goes past the collector's fence.
#[tokio::test]
async fn a_pass_of_a_store_that_lost_its_fence_takes_no_file() {
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    let store = kernel_store(&handler);
    let captured = capture_texts(&handler, &project, &made_up(2)).await;
    consumers_have_passed(&store);
    let raw = rusqlite::Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
    reserve(&raw, &store, &captured[1].detail.artifact_digest);
    end_session_with_no_hand_over(&store, &project);
    assert_eq!(ask_for(&store, 2), (2, 1));
    assert_eq!(stand(dir.path(), &captured), [false, true]);

    raw.execute("DELETE FROM artifact_ingestion_reservations", [])
        .unwrap();
    let raised = raw.execute(
        "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0",
        [],
    );
    assert_eq!(raised, Ok(1));
    assert_eq!(ask_again(&store), (1, 0));
    assert_eq!(stand(dir.path(), &captured), [false, true]);
}
