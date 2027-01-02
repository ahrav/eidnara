//! What a session stores and what its wrap-up asks for, where the daemon cannot read a configuration file whole or reads
//! one that turns memory off, and what each other call of such a route answers; there the route is opened as the host
//! opens one, over the project's own file on disk. Behind them, what a pass does whose consumer reads memory as off.

use super::blocking_unit_tests::BlockingGate;
use super::memory_auto_delivery_tests::{
    failed_command_request, failure_config, served_memory_rows,
};
use super::source_capture_tests::{
    pass, pass_on, pi_request, reopen_kernel_after_restart, report, settle, transform_with,
};
use super::use_outcome_writer_tests::seed_memories;
use super::*;
use crate::canonical_memory::Observed;
use crate::memory_reviewer::classifier_wire::{NEXT, SUBMIT};
use memory_store::memory_capture::{CaptureEnqueue, CaptureSource};

/// The project's own file as a refused write leaves it, as one that sets nothing, and as one that turns memory off.
const EMPTIED: &str = "";
const WHOLE: &str = "{}";
const OFF: &str = r#"{"memory": {"enabled": false}}"#;
/// One that turns capture off alone.
const NO_CAPTURE: &str = r#"{"memory": {"auto_capture": false}}"#;

/// Opens the Pi session's route at `project` as the host opens one, in the place of the route it had.
async fn bind_session(handler: &Handler, project: &Path) {
    let identity = kernel_route_fixtures::route_identity(project, "pi", "ses");
    let bound = handler.bind(test_route(7), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
}

/// A Pi session's route in a project whose own file holds `text`, or that has none, under a user's file that names a model and turns
/// capture on. The project holds one verified memory.
pub(super) async fn session_over(
    text: Option<&str>,
) -> (
    Handler,
    Arc<ProducerState>,
    Arc<MemoryStore>,
    tempfile::TempDir,
    PathBuf,
) {
    let producer = Arc::new(ProducerState::default());
    let (mut handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    let user = dir.path().join("user");
    let user_text =
        r#"{"history_summarizer": {"model": "test/model"}, "memory": {"auto_capture": true}}"#;
    for (root, text) in [(&user, Some(user_text)), (&project, text)] {
        std::fs::create_dir_all(root.join(".eidnara")).unwrap();
        if let Some(text) = text {
            std::fs::write(root.join(".eidnara/eidnara.jsonc"), text).unwrap();
        }
    }
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    core.fixed_config = None;
    core.tier_reader =
        Arc::new(move |root, held| config::read_tier(Some(root.unwrap_or(&user)), held));
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    bind_session(&handler, &project).await;
    (handler, producer, store, dir, project)
}

/// Neither the harness's own request nor a pass's checkpoint queues a message. The file that sets nothing is the control
/// that each of the two queues one here. The file that turns memory off leaves promotion on, which the emptied one does
/// not: a gate that asks promotion alone queues both there. The one that turns capture off leaves both on, over a user's file
/// that turns capture on. The status that the user asks for says which of the two it is.
#[tokio::test]
async fn a_session_over_an_emptied_file_queues_nothing_for_capture() {
    for (text, state, pending, says) in [
        (WHOLE, "accepted", [1, 2], "on"),
        (OFF, "disabled", [0, 0], "off"),
        (NO_CAPTURE, "disabled", [0, 0], "off"),
        (EMPTIED, "disabled", [0, 0], "off"),
    ] {
        let (handler, _producer, store, _dir, project) = session_over(Some(text)).await;
        let queued = || {
            let status = store.memory_capture_status(&capture_key(&project)).unwrap();
            status.pending
        };
        let typed = json!({"method": "memory.capture", "session_id": "ses", "messages": [
            {"id": "u1", "role": "user", "text": "Use port 4321 for staging."},
        ]});
        let answer = tool_body(handler.dispatch_value(test_route(7), typed).await);
        assert_eq!(answer["state"], state, "{text:?}: {answer}");
        assert_eq!(queued(), pending[0], "{text:?}: the request");
        let asked = json!({"method": "session.status", "session_id": "ses", "looks": true});
        let status = tool_body(handler.dispatch_value(test_route(7), asked).await);
        assert_eq!(status["capture"], says, "{text:?}");

        let answered = capture_ingress("m1", "assistant", "Staging uses port 4321.", 1);
        let pass = serde_json::to_value(capture_transform_request(&[answered])).unwrap();
        let served = call_transform_request(&handler, pass).await;
        assert_eq!(served["status"], "ok", "{text:?}: {served}");
        handler.tasks.close();
        handler.tasks.wait().await;
        assert_eq!(queued(), pending[1], "{text:?}: the pass's checkpoint");
    }
}

/// What an earlier route queued stays through a route over an emptied file, which offers none of it and adds nothing, and
/// a later route with memory on is handed it. The first route finds no file: a whole one would be held and stand in for
/// the emptied one.
#[tokio::test]
async fn a_row_queued_by_an_earlier_route_outlives_a_session_over_an_emptied_file() {
    let (handler, _producer, store, _dir, project) = session_over(None).await;
    let queue = || store.memory_capture_status(&capture_key(&project)).unwrap();
    let ask = async |request| tool_body(handler.dispatch_value(test_route(7), request).await);
    let typed = |id, text| {
        json!({"method": "memory.capture", "session_id": "ses",
            "messages": [{"id": id, "role": "user", "text": text}]})
    };
    let next = json!({"method": "memory.capture.next", "session_id": "ses", "model": "test/model"});
    let first = "Use port 4321 for staging.";
    assert_eq!(ask(typed("u1", first)).await["state"], "accepted");
    let queued = queue();
    assert_eq!(queued.pending, 1);

    let file = project.join(".eidnara/eidnara.jsonc");
    std::fs::write(&file, EMPTIED).unwrap();
    bind_session(&handler, &project).await;
    let refused = ask(typed("u2", "Use port 5432 for staging.")).await;
    assert_eq!(refused["state"], "disabled");
    let answered = capture_ingress("m1", "assistant", "Staging uses port 5432.", 1);
    let pass = serde_json::to_value(capture_transform_request(&[answered])).unwrap();
    assert_eq!(call_transform_request(&handler, pass).await["status"], "ok");
    let offered = ask(next.clone()).await;
    assert_eq!(offered["state"], "disabled", "{offered}");
    handler.tasks.close();
    handler.tasks.wait().await;
    assert_eq!(queue(), queued);

    std::fs::write(&file, WHOLE).unwrap();
    bind_session(&handler, &project).await;
    let offered = ask(next).await.to_string();
    assert!(offered.contains(first), "{offered}");
    assert!(!offered.contains("port 5432"), "{offered}");
}

/// A wrap-up of a session that Eidnara already folds, over a file that is emptied at the route's open and still at the
/// wrap-up: its prompt holds no project memory and asks for no fact, and a fact that the producer returns all the same is
/// dropped. The file that reads is the control that a wrap-up here does all three: its fact passes the check and is
/// turned away for want of a reviewer alone. So does one over the file that reads where the project was archived since
/// the route's open, and one that says `stores_memory` as `false`. A session that is new to the daemon has no wrap-up over
/// such a file.
#[tokio::test]
async fn a_wrapup_over_an_emptied_file_composes_no_memory_and_asks_for_no_fact() {
    for (text, archived, says, on) in [
        (WHOLE, false, None, true),
        (WHOLE, false, Some(true), true),
        (EMPTIED, false, None, false),
        (WHOLE, true, None, false),
        (WHOLE, false, Some(false), false),
    ] {
        let (handler, producer, store, _dir, project) = session_over(Some(text)).await;
        if archived {
            set_archive(&handler, &project, true).await;
        }
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.eidnara_folds = Some(true);
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        *producer.next_fact.lock().unwrap() = Some("[s1:0-7] A rule of the session.".to_owned());
        let mut wrapup = json!({"method": "session.wrapup", "session_id": "ses"});
        if let Some(says) = says {
            wrapup["stores_memory"] = json!(says);
        }
        let answer = tool_body(handler.dispatch_value(test_route(7), wrapup).await);
        assert_eq!(answer["disposition"], "completed", "{text:?}: {answer}");
        let prompts = producer.prompts.lock().unwrap();
        assert!(!prompts.is_empty(), "{text:?}: the wrap-up fired");
        for prompt in prompts.iter() {
            assert_eq!(prompt.contains("Rule a."), on, "{text:?}: {prompt}");
            let asks = !prompt.contains("<fact_extraction>disabled</fact_extraction>");
            assert_eq!(asks, on, "{text:?}: {prompt}");
        }
        let summarized = store.load("ses").unwrap().meta.history_summarizer;
        let refused = summarized.memory_reviewer_nonadmission.latest;
        let unavailable = memory_store::MemoryReviewerNonadmissionCode::MemoryReviewerUnavailable;
        assert_eq!(
            refused.map(|refused| refused.code),
            on.then_some(unavailable),
            "{text:?}"
        );
    }
}

/// The user's file of the table: capture, the review and its typed classifier are on, so that the project's file alone
/// closes a call.
const EVERY_FEATURE: &str = r#"{"history_summarizer": {"model": "test/model"}, "memory": {"auto_capture": true},
    "memory_reviewer": {"enabled": true, "classifier": "test/classifier"}}"#;
const CLASSIFIER: &str = "test/classifier";
/// The route of every call but those on `STAGED`, whose upload has all its pages.
const MAIN: u16 = 7;
const STAGED: u16 = 8;
/// A route beside those two that has the other verdict.
const OTHER: u16 = 9;

/// A member of an answer by its JSON pointer, and its value; the empty pointer is the whole answer. A transport error
/// reads `{"transport_error": code, "message": text}`.
type Stated = (&'static str, Value);

/// One call of the table, by its row in issue #1810. `on` is its answer over the whole file, the control that the
/// request reaches what it asks for; `off` is its answer over a file that turns memory off, and `unready` that answer
/// where the Kernel is not open, if it is another there.
struct Call {
    row: &'static str,
    route: u16,
    request: Value,
    on: Stated,
    off: Stated,
    unready: Option<Stated>,
}

fn answer_of(outcome: PreparedOutcome) -> Value {
    match outcome {
        PreparedOutcome::Error { code, message } => {
            json!({"transport_error": code, "message": message})
        }
        response => tool_body(response),
    }
}

/// A project that holds a record for each call to reach.
struct Records {
    handler: Handler,
    store: Arc<MemoryStore>,
    kernel: Arc<kernel::KernelStore>,
    project: PathBuf,
    artifact: String,
    lease: String,
    prepared: Value,
    forwarded: Value,
    dir: tempfile::TempDir,
    producer: Arc<ProducerState>,
}

impl Records {
    /// Writes the records and binds both routes over no project file, so memory is on for them.
    async fn seeded() -> Self {
        use kernel_route_fixtures as fixtures;
        let (handler, producer, store, dir, project) = session_over(None).await;
        std::fs::write(
            dir.path().join("user/.eidnara/eidnara.jsonc"),
            EVERY_FEATURE,
        )
        .unwrap();
        let kernel = handler.kernel.kernel_store().unwrap();
        activate_module_authority(
            &store,
            "context",
            "git:identity",
            project.to_str().unwrap(),
            "memories",
        );
        let digest = capture_key(&project);
        fixtures::seed_domain(&kernel);
        let note = fixtures::ingest_request("note", b"A note.", kernel::Sensitivity::Normal);
        let artifact = kernel.ingest_artifact(note).unwrap().digest;
        let scope = kernel_routes::ProjectBinding::new(&project).scope_id();
        kernel
            .commit(fixtures::intent("cites-the-note"), |envelope| {
                let mut spec =
                    fixtures::memory_decision_spec("mem-note", &scope, "PROJECT_RULES", "Rule n.");
                spec.evidence_id = Some("evidence-note".to_owned());
                envelope.insert_decision(spec)?;
                fixtures::verify_decision(envelope, "mem-note")?;
                Ok(String::new())
            })
            .unwrap();
        let served_commit_seq = kernel.tip().unwrap();
        kernel
            .commit(fixtures::intent("serves-mem-a"), |envelope| {
                envelope.insert_use_outcome(kernel::UseOutcomeSpec {
                    project_digest: digest.clone(),
                    harness: "pi".to_owned(),
                    session_id: "ses".to_owned(),
                    served_set_digest: kernel::served_set_digest(["mem-a"]),
                    composition_revision: 1,
                    served_commit_seq,
                    session_role: kernel::SessionRole::Primary,
                    recorded_at: now_ms(),
                    decision_object_ids: vec!["mem-a".to_owned()],
                })
            })
            .unwrap();
        for request in ["First request.", "Second request."] {
            let exchange = Arc::clone(&handler.review_classifiers);
            let digest = digest.clone();
            tokio::spawn(async move {
                let (wait, cancel) = (Duration::from_secs(600), CancellationToken::new());
                exchange
                    .classify(&digest, CLASSIFIER, request.to_owned(), wait, &cancel)
                    .await
            });
            tokio::task::yield_now().await;
        }
        let lease = handler.review_classifiers.next(&digest, CLASSIFIER);
        handler
            .set_edit_receipt_limits(Some(crate::edit_receipts::ReceiptLimits {
                max_keys: std::num::NonZeroUsize::new(4).unwrap(),
                retention: Duration::from_secs(120),
                append_allowance_bytes: 4096,
                replacement_capacity_bytes: 4096,
            }))
            .unwrap();
        let mut records = Self {
            handler,
            store,
            kernel,
            project,
            artifact,
            lease: lease.unwrap().lease,
            prepared: Value::Null,
            forwarded: Value::Null,
            dir,
            producer,
        };
        records.bind("pi").await;
        records.queue_and_stage().await;
        records
    }

    /// Queues one source, begins an upload on each route and forwards one prepared edit.
    async fn queue_and_stage(&mut self) {
        use kernel_route_fixtures as fixtures;
        let typed = json!([{"id": "u1", "role": "user", "text": "Use port 4321 for staging."}]);
        let queued = self.ask(
            MAIN,
            self.request("memory.capture", json!({"messages": typed})),
        );
        assert_eq!(queued.await["state"], "accepted");
        for (route, upload) in [(MAIN, "open"), (STAGED, "staged")] {
            let begin =
                fixtures::ingest_begin_request(&self.project, "ses", upload, b"Page one.", 1);
            let begun = self.ask(route, begin).await;
            assert_eq!(begun["state"]["kind"], "available", "{begun}");
        }
        let page = fixtures::ingest_page_request(&self.project, "ses", "staged", 0, b"Page one.");
        let staged = self.ask(STAGED, page).await;
        assert_eq!(staged["state"]["kind"], "available", "{staged}");
        self.prepared = self.ask(MAIN, self.prepare()).await;
        self.forwarded = self.ask(MAIN, self.apply()).await;
        assert_eq!(self.forwarded["kind"], "forwarded", "{}", self.forwarded);
    }

    fn write_file(&self, text: &str) {
        std::fs::write(self.project.join(".eidnara/eidnara.jsonc"), text).unwrap();
    }

    /// Opens both routes under `harness` over the project's file as it stands, in the place of the routes they had.
    async fn bind(&self, harness: &str) {
        self.bind_route(MAIN, harness).await;
        self.bind_route(STAGED, harness).await;
    }

    async fn bind_route(&self, route: u16, harness: &str) {
        let identity = kernel_route_fixtures::route_identity(&self.project, harness, "ses");
        let bound = self.handler.bind(test_route(route), identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
    }

    async fn ask(&self, route: u16, request: Value) -> Value {
        answer_of(
            self.handler
                .dispatch_value(test_route(route), request)
                .await,
        )
    }

    fn request(&self, method: &str, members: Value) -> Value {
        let mut request = kernel_route_fixtures::route_request(method, "ses", &self.project);
        for (name, value) in members.as_object().unwrap() {
            request[name] = value.clone();
        }
        request
    }

    fn context(&self, method: &str, members: Value) -> Value {
        let mut request = self.request(method, members);
        request["context_revision"] = json!("revision");
        request["representation"] = json!("representation");
        request["spans"] =
            json!([{"occurrence_id": "1".repeat(64), "buffer_len": 100, "span": [0, 10]}]);
        request["selection"] = json!(["1".repeat(64)]);
        request
    }

    fn prepare(&self) -> Value {
        self.context(
            "retrieval.prepare",
            json!({"action": "append", "edit_bytes": 10}),
        )
    }

    fn apply(&self) -> Value {
        let prepared = &self.prepared;
        self.context(
            "retrieval.apply",
            json!({
                "preparation_id": prepared["preparation_id"],
                "accounting_profile": prepared["accounting_profile"],
            }),
        )
    }
}

const SWITCHED_OFF_RUN: &str =
    "memory is off for this route's project, so memory_classifier.run_task classifies nothing";
const SWITCHED_OFF_TOOL: &str = "Error: memory is off for this project: a configuration file turns it off, or the daemon \
                                 could not read one whole (its log names the file), or the operator archived it.";

/// The calls whose answer the switch decides. A malformed request beside a call shows which checks its answer stands
/// ahead of or behind. The control takes them in this order: row 7's upload takes the place of the one row 9 finishes,
/// and the receipt that row 11 applies is confirmed behind it.
fn answered_without_the_store(records: &Records) -> Vec<Call> {
    use kernel_route_fixtures as fixtures;
    let project = &records.project;
    let call = |row, route, request, on, off| Call {
        row,
        route,
        request,
        on,
        off,
        unready: None,
    };
    let main =
        |row, method, members, on, off| call(row, MAIN, records.request(method, members), on, off);
    let whole = |answer| ("", answer);
    let state = |state| whole(json!({ "state": state }));
    let disabled = || whole(json!({"kind": "terminal", "terminal": "disabled"}));
    let refused = || state(json!({"kind": "invalid", "reason": "admission_policy"}));
    let decision = |decision| {
        whole(json!({"state": {"kind": "available"}, "decision": {"refused": decision}}))
    };
    let invalid_params = || ("/transport_error", json!("invalid_params"));
    let egress = |digest, destination| {
        fixtures::egress_request(project, "ses", digest, destination, "normal", "mem-note")
    };
    let tool = |text| whole(json!({"content": [{"type": "text", "text": text}], "isError": true}));
    let named = json!({"classifier": CLASSIFIER});
    let answered = json!({"classifier": CLASSIFIER, "lease": records.lease, "answers": {}});
    let unleased = json!({"classifier": CLASSIFIER, "lease": ""});
    let run = json!({"task": CLASSIFY_TASK, "command_id": "run", "authority_generation": 0,
        "payload": {"object_ids": ["mem-a"], "model_chain": ["test/model"], "timeout_ms": 1000}});
    let two = ["mem-a", "never-written"].map(|id| json!({"object_id": id, "source_revision": 1}));
    let undigested = json!({"object_id": "mem-a", "source_revision": 1, "artifact_digest": "none"});
    // A member past its bound: an id of 513 bytes, 1,025 candidates, and a digest of 64 bytes that are no lowercase hex.
    let long = "m".repeat(513);
    let long_id = json!({"object_id": long, "source_revision": 1});
    let crowd = (0..1025).map(|n| json!({"object_id": format!("mem-{n}"), "source_revision": 1}));
    let upper = "A".repeat(64);
    let page = fixtures::ingest_page_request(project, "ses", "open", 0, b"Page one.");
    let begin = fixtures::ingest_begin_request(project, "ses", "later", b"Page one.", 1);
    let forwarded = json!({"preparation_id": records.prepared["preparation_id"], "outcome": "keep",
        "forwarded_identity": records.forwarded["forwarded_identity"], "applied_identity": records.forwarded["forwarded_identity"]});
    let identity = json!({"causal_identity": "a".repeat(64)});
    let mut unknown = identity.clone();
    unknown["unknown"] = json!(1);
    let mut calls = vec![
        main(
            "1 next",
            NEXT,
            named,
            ("/state", json!("work")),
            state(json!("disabled")),
        ),
        main(
            "1 submit",
            SUBMIT,
            answered,
            ("/state", json!("processed")),
            state(json!("disabled")),
        ),
        main(
            "1 submit malformed",
            SUBMIT,
            unleased,
            invalid_params(),
            state(json!("disabled")),
        ),
        main(
            "2",
            "memory.capture.status",
            json!({}),
            ("/pending", json!(1)),
            whole(
                json!({"state": "available", "pending": 0, "prepared": 0, "completed": 0, "failed": 0}),
            ),
        ),
        main(
            "3",
            "memory_classifier.run_task",
            run,
            ("/transport_error", json!("authority_generation_mismatch")),
            whole(json!({"transport_error": "authority_not_module", "message": SWITCHED_OFF_RUN})),
        ),
        call(
            "4",
            MAIN,
            json!({"name": "eidnara_memory", "arguments": {"action": "get", "memory_project": "another"}}),
            (
                "/transport_error",
                json!("facade_project_vocabulary_mismatch"),
            ),
            tool(SWITCHED_OFF_TOOL),
        ),
        call(
            "5",
            MAIN,
            fixtures::eligibility_request(project, "ses", "local", two.to_vec()),
            ("/verdicts/0/verdict", json!("ok")),
            whole(
                json!({"state": {"kind": "available"}, "known_as_of": 0, "cache_hits": 0, "verdicts": [
                    {"object_id": "mem-a", "verdict": "retracted"},
                    {"object_id": "never-written", "verdict": "retracted"},
                ]}),
            ),
        ),
        call(
            "5 malformed",
            MAIN,
            fixtures::eligibility_request(project, "ses", "local", vec![undigested]),
            invalid_params(),
            invalid_params(),
        ),
        call(
            "5 long id",
            MAIN,
            fixtures::eligibility_request(project, "ses", "local", vec![long_id]),
            invalid_params(),
            invalid_params(),
        ),
        call(
            "5 too many",
            MAIN,
            fixtures::eligibility_request(project, "ses", "local", crowd.collect()),
            invalid_params(),
            invalid_params(),
        ),
        call(
            "6 local",
            MAIN,
            egress(&records.artifact, "local"),
            ("/decision", json!("allowed")),
            decision("wrong_scope"),
        ),
        call(
            "6 remote",
            MAIN,
            egress(&records.artifact, "remote"),
            ("/decision", json!("allowed")),
            decision("unknown_sensitive"),
        ),
        call(
            "6 malformed",
            MAIN,
            egress("no-digest", "local"),
            ("/state/reason", json!("invalid_input")),
            state(json!({"kind": "invalid", "reason": "invalid_input"})),
        ),
        call(
            "6 malformed, 64 bytes",
            MAIN,
            egress(&upper, "remote"),
            ("/state/reason", json!("invalid_input")),
            state(json!({"kind": "invalid", "reason": "invalid_input"})),
        ),
        call(
            "8",
            MAIN,
            page,
            ("/state/kind", json!("available")),
            refused(),
        ),
        call(
            "9",
            STAGED,
            fixtures::ingest_finish_request(project, "ses", "staged"),
            ("/handle/evidence_id", json!("evidence-staged")),
            refused(),
        ),
        call(
            "7",
            STAGED,
            begin,
            ("/state/kind", json!("available")),
            refused(),
        ),
    ];
    for (row, method) in [
        ("7 malformed", "kernel.artifact.ingest.begin"),
        ("8 malformed", "kernel.artifact.ingest.page"),
        ("9 malformed", "kernel.artifact.ingest.finish"),
    ] {
        calls.push(main(
            row,
            method,
            json!({"unknown": 1}),
            invalid_params(),
            refused(),
        ));
    }
    let candidates = main(
        "10",
        "review.candidates",
        json!({"decision_object_id": "mem-a"}),
        ("/kind", json!("page")),
        disabled(),
    );
    let unnamed = main(
        "10 malformed",
        "review.candidates",
        json!({"decision_object_id": ""}),
        invalid_params(),
        invalid_params(),
    );
    let outsized = main(
        "10 long id",
        "review.candidates",
        json!({"decision_object_id": long}),
        invalid_params(),
        invalid_params(),
    );
    for call in [candidates, unnamed, outsized] {
        let unready = Some(("/state/kind", json!("unavailable")));
        calls.push(Call { unready, ..call });
    }
    calls.extend([
        call("11 prepare", MAIN, records.prepare(), ("/kind", json!("prepared")), disabled()),
        call("11 apply", MAIN, records.apply(), ("/state", json!("in_flight")), disabled()),
        main("11 confirm", "retrieval.confirm", forwarded, ("/state", json!("complete")), disabled()),
        main("11 malformed", "retrieval.confirm", json!({"unknown": 1}), invalid_params(), disabled()),
        main("12 list", "review.list", json!({}), ("/kind", json!("page")), disabled()),
        main("12 list malformed", "review.list", json!({"unknown": 1}), invalid_params(), disabled()),
        main("12 read", "review.read", identity, ("/terminal", json!("not_selected")), disabled()),
        main("12 read malformed", "review.read", unknown, invalid_params(), disabled()),
        main("13", "review.use_outcome", json!({"object_id": "mem-a"}), ("/served_sessions", json!(1)),
            whole(json!({"kind": "counts", "object_id": "mem-a", "served_sessions": 0, "disputed_after_serve": 0}))),
        main("13 malformed", "review.use_outcome", json!({"object_id": ""}), invalid_params(), invalid_params()),
        main("13 long id", "review.use_outcome", json!({"object_id": long}), invalid_params(), invalid_params()),
    ]);
    calls
}

/// The calls that ask nothing of the switch: the acceptance, whose gate is the owner's record, and the operator's search
/// lifecycle.
fn left_as_they_are(records: &Records) -> Vec<Value> {
    let mut accept = json!({"causal_identity": "a".repeat(64), "operation_key": "",
        "reference": {"database_incarnation_id": "i", "candidate_id": "c", "payload_digest": "d"},
        "target": {"kind": "staged_candidate", "candidate_id": "c"}});
    let unkeyed = accept.clone();
    accept["operation_key"] = json!("accept");
    let mut calls = [accept, unkeyed]
        .map(|members| records.request("review.accept", members))
        .to_vec();
    calls.extend(search_lifecycle(records));
    calls
}

/// The operator's five calls.
fn search_lifecycle(records: &Records) -> [Value; 5] {
    let abandon = json!({"operator_id": "operator", "reason": "reason"});
    [
        ("search.lifecycle.status", json!({})),
        ("search.lifecycle.rebuild", json!({})),
        ("search.lifecycle.disable", json!({})),
        (
            "search.lifecycle.recover",
            json!({"authorization_ref": "ref"}),
        ),
        ("search.lifecycle.abandon", abandon),
    ]
    .map(|(method, members)| records.request(method, members))
}

/// Which stores are open as the calls arrive; a run takes the three in this order.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    BothStores,
    KernelAlone,
    Neither,
}

impl Open {
    const ALL: [Self; 3] = [Self::BothStores, Self::KernelAlone, Self::Neither];

    fn set(self, records: &Records) {
        match self {
            Self::BothStores => {}
            Self::KernelAlone => *records.handler.store.lock().unwrap() = None,
            Self::Neither => {
                let kind = kernel_routes::UnavailableKind::Store;
                records.handler.kernel.mark_unavailable(kind);
            }
        }
    }
}

impl Records {
    /// Both routes opened under `harness` over a file that holds `text`, and behind them one of the same session over that
    /// file written whole again.
    async fn with_memory_off(harness: &str, text: &str) -> Self {
        let records = Self::seeded().await;
        records.write_file(text);
        records.bind(harness).await;
        records.write_file(WHOLE);
        records.bind_route(OTHER, harness).await;
        records
    }

    /// Sends each call over routes whose memory is on and lists the answers that do not reach what the call asks for.
    /// The Kernel's commit count moves by one, for the upload that row 9 finishes.
    async fn reached(&self) -> Vec<String> {
        let tip = self.kernel.tip().unwrap();
        let mut wrong = self.unlike(false, |_| true).await;
        let moved = self.kernel.tip().unwrap() - tip;
        if moved != 1 {
            wrong.push(format!("row 9 commits once: the count moved by {moved}"));
        }
        wrong
    }

    /// Sends each call twice over routes whose memory is off, behind a request of a kernel route for another project,
    /// and lists the answers that are not the call's own.
    async fn withheld(&self, open: Open) -> Vec<String> {
        let mut wrong = Vec::new();
        for call in answered_without_the_store(self) {
            let method = call.request["method"].as_str().unwrap_or_default();
            let kernel_routes = ["kernel.", "retrieval.", "review."];
            if kernel_routes.iter().any(|name| method.starts_with(name)) {
                let mut foreign = call.request.clone();
                foreign["project_root"] = json!("/another-project");
                let answer = self.ask(call.route, foreign).await;
                if answer["state"]["reason"] != "project_mismatch" {
                    wrong.push(format!("{} of another project: {answer}", call.row));
                }
            }
            let unready = call.unready.filter(|_| open == Open::Neither);
            let (member, stated) = unready.unwrap_or(call.off);
            for _ in 0..2 {
                let answer = self.ask(call.route, call.request.clone()).await;
                if answer.pointer(member) != Some(&stated) {
                    wrong.push(format!("{}: {answer}", call.row));
                }
            }
        }
        wrong
    }

    /// How often a connection of the Kernel's store was taken, by a reader's plain lock and under a budget.
    fn readers(&self) -> (usize, usize) {
        (
            self.kernel.plain_reader_acquisitions_for_test(),
            self.kernel.controlled_acquisitions_for_test(),
        )
    }

    fn stored(&self) -> (i64, memory_store::memory_capture::CaptureQueueStatus) {
        let queued = self
            .store
            .memory_capture_status(&capture_key(&self.project));
        (self.kernel.tip().unwrap(), queued.unwrap())
    }

    async fn queued(&self, route: u16) -> Value {
        self.ask(route, self.request("memory.capture.status", json!({})))
            .await
    }

    /// Installs a lifecycle owner, which holds no record, and sends the operator's five calls over the route whose
    /// memory is off and over the route of the same session whose memory is on. Lists the calls that the two routes
    /// answer differently, and those that do not reach the owner over the second: behind it every answer has a `kind`,
    /// and none is `unavailable`, the answer where no owner is installed.
    async fn operated(&self) -> Vec<String> {
        use host_runtime::local_embeddings::LocalEmbeddingsComponent;
        let lane = LocalEmbeddingsComponent::unsupported("no lane");
        let owner = crate::search_lifecycle_owner::SearchLifecycleOwner::for_home(
            self.dir.path(),
            Arc::clone(&self.kernel),
            lane,
        );
        *self.handler.search_lifecycle.lock().unwrap() = Some(Arc::new(owner));
        let mut wrong = Vec::new();
        for request in search_lifecycle(self) {
            let off = self.ask(MAIN, request.clone()).await;
            let on = self.ask(OTHER, request.clone()).await;
            if on["kind"].is_null() || on["terminal"] == "unavailable" || off != on {
                wrong.push(format!("{request}: {off}, and with memory on {on}"));
            }
        }
        wrong
    }
}

/// The control of the table below: over the whole file each call reaches what it asks for, and together they read both
/// stores, also where a route of the same session was opened meanwhile with memory off. The answers of the calls that ask
/// nothing of the switch are returned for each set of open stores.
async fn over_the_whole_file() -> Vec<Value> {
    let records = Records::seeded().await;
    records.write_file(WHOLE);
    records.bind("pi").await;
    records.write_file(OFF);
    records.bind_route(OTHER, "pi").await;
    records.write_file(WHOLE);
    assert_eq!(records.queued(OTHER).await["pending"], 0);
    let readers = records.readers();
    records.store.start_statement_work_ledger();
    let wrong = records.reached().await;
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_ne!(records.readers().1, readers.1);
    assert!(!records.store.take_statement_work().is_empty());
    // The two decisions of row 6 are the ones an open store gives for an artifact and an owner that nobody wrote.
    let nobody = "0".repeat(64);
    for (destination, reason) in [("local", "wrong_scope"), ("remote", "unknown_sensitive")] {
        let unwritten = kernel_route_fixtures::egress_request(
            &records.project,
            "ses",
            &nobody,
            destination,
            "normal",
            "never-written",
        );
        let answer = records.ask(MAIN, unwritten).await;
        let whole = json!({"state": {"kind": "available"}, "decision": {"refused": reason}});
        assert_eq!(answer, whole);
    }
    let mut kept = Vec::new();
    for open in Open::ALL {
        open.set(&records);
        let queued = records.queued(MAIN).await;
        let closed = queued["transport_error"] == "store_unavailable";
        assert_eq!(closed, open != Open::BothStores, "{queued}");
        let object = json!({"object_id": "mem-a"});
        let counted = records.ask(MAIN, records.request("review.use_outcome", object));
        let unready = counted.await["state"]["kind"] == "unavailable";
        assert_eq!(unready, open == Open::Neither);
        for request in left_as_they_are(&records) {
            kept.push(records.ask(MAIN, request).await);
        }
    }
    kept
}

/// Over a file that turns memory off, and over an emptied one, on a route opened as `pi` and as `cli`, and over the first
/// as `opencode` too, each call gives its own answer whichever stores are open, and again when it is repeated. With both
/// open none is read, and neither the Kernel's commit count nor the capture queue moves; the uploads, the classifier's
/// requests and the receipts stand as they were, since routes opened with memory on then answer every call as in the
/// control. The verdict is the route's own: it outlasts a later write of the file that turns memory on, and a route of the
/// session opened behind that write has the other one. A call that asks nothing of the switch answers as over the whole
/// file throughout, and where a lifecycle owner that holds no record is installed, the operator's five reach it over such
/// a route and answer as over one whose memory is on.
#[tokio::test]
async fn a_route_whose_memory_is_off_hands_out_and_stores_nothing() {
    let kept = over_the_whole_file().await;
    let mut wrong = Vec::new();
    for (harness, text) in [
        ("pi", OFF),
        ("pi", EMPTIED),
        ("cli", OFF),
        ("cli", EMPTIED),
        ("opencode", OFF),
    ] {
        let records = Records::with_memory_off(harness, text).await;
        let mut kept = kept.iter();
        for open in Open::ALL {
            open.set(&records);
            let before = (open == Open::BothStores).then(|| (records.stored(), records.readers()));
            records.store.start_statement_work_ledger();
            let mut found = records.withheld(open).await;
            let (readers, read) = (records.readers(), records.store.take_statement_work());
            if let Some((stored, taken)) = before {
                if readers != taken || !read.is_empty() {
                    found.push(format!(
                        "a store was read: {taken:?}, then {readers:?}, {read:?}"
                    ));
                }
                if records.stored() != stored {
                    found.push(format!("stored {stored:?}, then {:?}", records.stored()));
                }
                assert_eq!(records.queued(OTHER).await["pending"], 1);
            }
            for request in left_as_they_are(&records) {
                let answer = records.ask(MAIN, request.clone()).await;
                if Some(&answer) != kept.next() {
                    found.push(format!("{request}: {answer}"));
                }
            }
            let run = |row| format!("over {text:?}, {harness}, {open:?}: {row}");
            wrong.extend(found.into_iter().map(run));
        }

        let records = Records::with_memory_off(harness, text).await;
        records.withheld(Open::BothStores).await;
        records.bind("pi").await;
        let run = |row| format!("over {text:?}, {harness}, then with memory on: {row}");
        wrong.extend(records.reached().await.into_iter().map(run));
    }
    let records = Records::with_memory_off("pi", OFF).await;
    let run = |row| format!("with a lifecycle owner: {row}");
    wrong.extend(records.operated().await.into_iter().map(run));
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The daemon refuses a plugin's write of a memory over an emptied project file by itself, whatever the client read there,
/// and writes nothing. The same request commits on the session's route that was opened over the whole file. Rejects a daemon
/// that leaves this refusal to its clients, or that takes the emptied file for none.
#[tokio::test]
async fn a_plugins_commit_over_an_emptied_file_is_refused() {
    for harness in ["pi", "opencode"] {
        let records = Records::with_memory_off(harness, EMPTIED).await;
        let request = records.commit("typed", vec![insertion("mem-typed")]);
        let tip = records.kernel.tip().unwrap();

        let refused = records.ask(MAIN, request.clone()).await;

        let policy = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
        assert_eq!(refused, policy, "{harness}");
        assert_eq!(records.kernel.tip().unwrap(), tip, "{harness}");
        let written = records.ask(OTHER, request).await;
        assert_eq!(
            written["state"]["kind"], "available",
            "{harness}: {written}"
        );
        assert_eq!(records.kernel.tip().unwrap(), tip + 1, "{harness}");
    }
}

/// The page of a route whose memory is off for every read but the user's list.
const EMPTY_PAGE: &str = r#"{"gated":false,"known_as_of":0,"rows":[],"state":{"kind":"available"},"tip":0,"truncated":false}"#;
/// The user's file that turns memory off. It names a model and turns capture on, so memory's own switch closes the route.
const USER_OFF: &str = r#"{"history_summarizer": {"model": "test/model"}, "memory": {"enabled": false, "auto_capture": true}}"#;
/// The user's marks that apply where memory is off, and the disposition that each gives an active memory.
const USERS_MARKS: [(&str, &str); 3] = [
    ("mark_stale", "stale"),
    ("explicit_reject", "rejected"),
    ("quarantine", "quarantined"),
];

fn mark(object_id: &str, event: &str) -> Value {
    json!({"op": "disposition", "object_id": object_id, "event": event})
}

fn insertion(object_id: &str) -> Value {
    json!({"op": "insert_decision", "spec": {
        "decision_id": format!("{object_id}-decision"),
        "object_id": object_id,
        "domain_id": "memory",
        "decision_kind": "PROJECT_RULES",
        "payload": {"summary": "Rule t.", "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": 1,
    }})
}

fn dispute(event: &str) -> Value {
    let mut operation = mark("mem-a", event);
    operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": "a".repeat(40)});
    operation
}

impl Records {
    /// `MAIN` opened under `harness` over a file that turns memory off, the project's own with the text `project` or else
    /// the user's, and `OTHER` opened ahead of that write, so its memory is on. Both answer while the file stands so.
    async fn off_beside_on(harness: &str, project: Option<&str>) -> Self {
        let records = Self::seeded().await;
        records.bind_route(OTHER, harness).await;
        if let Some(text) = project {
            records.write_file(text);
        } else {
            let user = records.dir.path().join("user/.eidnara/eidnara.jsonc");
            std::fs::write(user, USER_OFF).unwrap();
        }
        records.bind_route(MAIN, harness).await;
        records
    }

    /// The bytes of the answer to `request`, or the code of its transport error.
    async fn bytes(&self, route: u16, request: &Value) -> String {
        let answered = self
            .handler
            .dispatch_value(test_route(route), request.clone());
        match answered.await {
            PreparedOutcome::Response(bytes) => String::from_utf8(bytes.to_vec()).unwrap(),
            PreparedOutcome::Error { code, .. } => code,
            other => panic!("{request}: {other:?}"),
        }
    }

    fn read(&self, members: Value) -> Value {
        let mut request =
            kernel_route_fixtures::read_request(&self.project, "ses", "explicit_search", None);
        for (name, value) in members.as_object().unwrap() {
            request[name] = value.clone();
        }
        request
    }

    /// A commit as the user's command sends one.
    fn commit(&self, key: &str, operations: Vec<Value>) -> Value {
        let project = &self.project;
        let mut request =
            kernel_route_fixtures::commit_request(project, "ses", key, operations, Vec::new());
        request["source_kind"] = json!("user");
        request
    }

    fn preview(&self, key: &str, operations: Vec<Value>) -> Value {
        let mut request = self.commit(key, operations);
        request["preview"] = json!(true);
        request
    }

    /// Writes the memory `object_id`, whose admission rests on a valid approval.
    fn approve(&self, object_id: &str) {
        use kernel::{EventKind, SourceClass, TaintClass};
        use kernel_route_fixtures as fixtures;
        let scope = kernel_routes::ProjectBinding::new(&self.project).scope_id();
        let approval = format!("{object_id}-approval");
        self.kernel
            .commit(fixtures::intent(&approval), |envelope| {
                let mut accepted =
                    fixtures::memory_decision_spec(&approval, &scope, "adr_accepted", "Approved.");
                accepted.source_kind = "user".to_owned();
                envelope.insert_decision(accepted)?;
                kernel_routes::commit::accept_statement(envelope, &approval)?;
                envelope.insert_decision(fixtures::memory_decision_spec(
                    object_id,
                    &scope,
                    "PROJECT_RULES",
                    "Rule b.",
                ))?;
                let inferred = (SourceClass::ModelInference, TaintClass::AssistantInference);
                let mut verified =
                    fixtures::admission(object_id, EventKind::Verify, None, inferred);
                verified.event.approval_object_id = Some(approval.clone());
                envelope.record_admission(verified)?;
                Ok(String::new())
            })
            .unwrap();
    }

    /// How many rows the Kernel's registry holds, live and retired.
    fn registered(&self) -> i64 {
        let db = rusqlite::Connection::open(self.kernel.db_path_for_test()).unwrap();
        db.query_row("SELECT COUNT(*) FROM object_registry", [], |row| row.get(0))
            .unwrap()
    }
}

/// The ids of the memories of an answered page, in the page's order.
fn listed(page: &str) -> Vec<String> {
    let page: Value = serde_json::from_str(page).unwrap_or_else(|_| panic!("no page: {page}"));
    let rows = page["rows"].as_array().expect("a page has rows");
    let id = |row: &Value| row["object"]["object_id"].as_str().unwrap().to_owned();
    rows.iter()
        .filter(|row| row["object"]["object_kind"] == "decision")
        .map(id)
        .collect()
}

/// Where a file turns memory off, the project's or the user's, or an emptied one of the project's does, a read that
/// carries `user_list` as `true` is answered byte for byte as on a route whose memory is on, whatever harness opened the
/// route, and by the store's state where the store is not open. Every other read, in the forms of the memory tool and of
/// the search tool too, gets the empty page there. A value that is no boolean is refused on both routes, a read under
/// another project's root too, and with memory on the member changes nothing. The room of a block is told by the files as
/// they are now. Rejects a daemon that serves every read there, one that takes `false` for the word, and one that serves
/// the rows of another project.
#[tokio::test]
async fn the_users_list_alone_is_read_where_memory_is_off() {
    for (harness, project) in [
        ("pi", Some(OFF)),
        ("pi", Some(EMPTIED)),
        ("pi", None),
        ("opencode", Some(OFF)),
        ("opencode", None),
        ("cli", Some(OFF)),
    ] {
        let case = format!("{harness}, over the project's file {project:?}");
        let records = Records::off_beside_on(harness, project).await;
        let elsewhere = records.dir.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        let foreign = [("mem-foreign", "Rule f."), ("mem-foreign-2", "Rule g.")];
        seed_memories(&records.kernel, &elsewhere, &foreign);
        let forms = [
            json!({"block_room": true}),
            json!({"object_ids": ["mem-a", "mem-foreign"]}),
            json!({"surface": "auto_inject"}),
        ];
        for form in &forms {
            let plain = records.read(form.clone());
            let on = records.bytes(OTHER, &plain).await;
            assert!(listed(&on).contains(&"mem-a".to_owned()), "{case}: {on}");
            assert!(!on.contains("mem-foreign"), "{case}: {on}");
            assert!(!on.contains("block_left_out"), "{case}: {on}");
            let mut asked = plain.clone();
            asked["user_list"] = json!(true);
            assert_eq!(records.bytes(MAIN, &asked).await, on, "{case}: {form}");
            assert_eq!(records.bytes(OTHER, &asked).await, on, "{case}: {form}");
            asked["user_list"] = json!(false);
            for unasked in [&plain, &asked] {
                let readers = records.readers();
                let answer = records.bytes(MAIN, unasked).await;
                assert_eq!(records.readers(), readers, "{case}: {unasked}");
                assert_eq!(answer, EMPTY_PAGE, "{case}: {unasked}");
            }
            assert_eq!(records.bytes(OTHER, &asked).await, on, "{case}: {form}");
        }
        let mut misplaced = records.read(json!({"user_list": true}));
        misplaced["project_root"] = json!(elsewhere);
        let mismatch = json!({"state": {"kind": "invalid", "reason": "project_mismatch"}});
        for route in [MAIN, OTHER] {
            let answer = records.ask(route, misplaced.clone()).await;
            assert_eq!(answer, mismatch, "{case}");
        }
        let ranked = records.read(json!({"gated": true}));
        let empty = EMPTY_PAGE.replace(r#""gated":false"#, r#""gated":true"#);
        assert_eq!(records.bytes(MAIN, &ranked).await, empty, "{case}");
        for value in [json!(1), Value::Null, json!("yes")] {
            let asked = records.read(json!({"user_list": value}));
            for route in [MAIN, OTHER] {
                let answer = records.bytes(route, &asked).await;
                assert_eq!(answer, "invalid_params", "{case}: {asked}");
            }
        }

        records.write_file(WHOLE);
        let user = records.dir.path().join("user/.eidnara/eidnara.jsonc");
        std::fs::write(user, EVERY_FEATURE).unwrap();
        let plain = records.read(json!({"block_room": true}));
        let mut asked = plain.clone();
        asked["user_list"] = json!(true);
        let fitted = records.ask(MAIN, asked).await;
        assert_eq!(fitted["block_left_out"], json!([]), "{case}: {fitted}");
        assert_eq!(records.bytes(MAIN, &plain).await, EMPTY_PAGE, "{case}");

        Open::Neither.set(&records);
        let asked = records.read(json!({"user_list": true}));
        let unready = json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
        assert_eq!(records.ask(MAIN, asked).await, unready, "{case}");
        let plain = records.read(json!({}));
        assert_eq!(records.bytes(MAIN, &plain).await, EMPTY_PAGE, "{case}");
    }
}

/// Behind the user's list and each of the user's marks the route is as closed as ahead of them: no row is added to the
/// registry, a message that is handed in is refused and none waits for capture, `kernel.chain` finds nothing, a pass
/// carries no memory, where the same pass on a route whose memory is on does, and each call of the table above is
/// withheld. Rejects a list or a mark that turns the switch of its route back on.
#[tokio::test]
async fn the_users_list_and_marks_open_nothing_else_of_a_route_whose_memory_is_off() {
    for harness in ["pi", "opencode"] {
        let records = Records::with_memory_off(harness, OFF).await;
        let (tip, queued) = records.stored();
        let registered = records.registered();

        let asked = records.read(json!({"user_list": true}));
        let page = records.bytes(MAIN, &asked).await;
        assert_eq!(listed(&page), ["mem-note", "mem-a"], "{harness}: {page}");
        for (event, _) in USERS_MARKS {
            let marked = records.ask(MAIN, records.commit(event, vec![mark("mem-a", event)]));
            assert_eq!(
                marked.await["receipt"]["replayed"],
                false,
                "{harness}: {event}"
            );
            let plain = records.bytes(MAIN, &records.read(json!({}))).await;
            assert_eq!(plain, EMPTY_PAGE, "{harness}: {event}");
        }

        let wrong = records.withheld(Open::BothStores).await;
        assert!(wrong.is_empty(), "{harness}: {wrong:#?}");
        let typed = json!([{"id": "u2", "role": "user", "text": "Use port 5432 for staging."}]);
        let offered = records.request("memory.capture", json!({"messages": typed}));
        assert_eq!(
            records.ask(MAIN, offered).await["state"],
            "disabled",
            "{harness}"
        );
        let chain = records.request("kernel.chain", json!({"ids": ["mem-note"]}));
        let absent = json!({"state": {"kind": "available"}, "chains": [{"state": "absent"}]});
        assert_eq!(records.ask(MAIN, chain).await, absent, "{harness}");
        let turns = [("a1b2c3d1", "user", "Run the suite.")];
        let carries = async |route| {
            let turns = native_turns(harness, &turns, None);
            let answer = pass_on(&records.handler, test_route(route), turns).await;
            records.handler.tasks.close();
            records.handler.tasks.wait().await;
            records.handler.tasks.reopen();
            answer.to_string().contains("Rule n.")
        };
        assert!(!carries(MAIN).await, "{harness}");
        assert_eq!(records.stored(), (tip + 3, queued), "{harness}");
        assert_eq!(records.registered(), registered, "{harness}");
        assert!(
            records.producer.prompts.lock().unwrap().is_empty(),
            "{harness}"
        );
        assert!(carries(OTHER).await, "{harness}");
    }
}

/// On a route of each harness but `cli` whose memory is off, a plugin's or another, each of the user's marks is judged by
/// its preview, applied by its commit and answered from its receipt when it is sent again, over a route whose memory is
/// on too, and the other way round. Two marks in one commit apply in their order. An approval that is `null` is
/// none. `mark_stale` brings a rejected memory back under the approval that the memory's own admission holds and is denied
/// without one, and a mark that cites evidence is refused as it is with memory on. Rejects a daemon that refuses every
/// commit of a plugin there.
#[tokio::test]
async fn the_users_marks_apply_where_memory_is_off() {
    for (harness, project) in [
        ("pi", Some(OFF)),
        ("pi", Some(EMPTIED)),
        ("opencode", Some(OFF)),
        ("another-harness", Some(OFF)),
        ("pi", None),
    ] {
        let records = Records::off_beside_on(harness, project).await;
        let plain = records.bytes(MAIN, &records.read(json!({}))).await;
        assert_eq!(plain, EMPTY_PAGE, "{harness}, {project:?}");
        records.approve("mem-b");
        records.approve("mem-c");
        let memories = USERS_MARKS.map(|(event, _)| (event, "Rule."));
        seed_memories(&records.kernel, &records.project, &memories);
        for (event, disposition) in USERS_MARKS {
            let case = format!("{harness}, over the project's file {project:?}, {event}");
            let tip = records.kernel.tip().unwrap();
            let previewed = records.ask(MAIN, records.preview(event, vec![mark(event, event)]));
            let previewed = previewed.await;
            let judged = &previewed["previews"][0];
            assert_eq!(judged["disposition"], disposition, "{case}: {previewed}");
            assert_eq!(records.kernel.tip().unwrap(), tip, "{case}");

            let request = records.commit(event, vec![mark(event, event)]);
            let applied = records.ask(MAIN, request.clone()).await;
            let receipt = json!({"commit_seq": tip + 1, "replayed": false});
            assert_eq!(applied["receipt"], receipt, "{case}: {applied}");
            let verdict = &applied["dispositions"][0];
            assert_eq!(verdict["previous_disposition"], "active", "{case}");
            assert_eq!(verdict["disposition"], disposition, "{case}");

            for route in [MAIN, OTHER] {
                let replayed = records.ask(route, request.clone()).await;
                let receipt = json!({"commit_seq": tip + 1, "replayed": true});
                assert_eq!(replayed["receipt"], receipt, "{case}: {replayed}");
                assert_eq!(replayed["dispositions"], applied["dispositions"], "{case}");
            }
            assert_eq!(records.kernel.tip().unwrap(), tip + 1, "{case}");
        }
        let both = ["explicit_reject", "mark_stale"].map(|event| mark("mem-c", event));
        let both = records.commit("both", both.to_vec());
        let applied = records.ask(OTHER, both.clone()).await;
        let tip = records.kernel.tip().unwrap();
        let replayed = records.ask(MAIN, both).await;
        let receipt = json!({"commit_seq": tip, "replayed": true});
        assert_eq!(replayed["receipt"], receipt, "{harness}: {replayed}");
        assert_eq!(
            replayed["dispositions"], applied["dispositions"],
            "{harness}"
        );
        assert_eq!(records.kernel.tip().unwrap(), tip, "{harness}");
        let mut unapproved = mark("mem-note", "mark_stale");
        unapproved["approval_object_id"] = Value::Null;
        let previewed = records.preview("null", vec![unapproved.clone()]);
        let previewed = records.ask(MAIN, previewed).await;
        assert_eq!(
            previewed["previews"][0]["disposition"], "stale",
            "{previewed}"
        );
        let applied = records
            .ask(MAIN, records.commit("null", vec![unapproved]))
            .await;
        assert_eq!(
            applied["dispositions"][0]["disposition"], "stale",
            "{applied}"
        );
        let both = vec![
            mark("mem-b", "explicit_reject"),
            mark("mem-b", "mark_stale"),
        ];
        let way_back = records.preview("way back", both);
        let judged = records.ask(MAIN, way_back.clone()).await;
        assert_eq!(judged["previews"][1]["disposition"], "stale", "{judged}");
        assert_eq!(
            judged,
            records.ask(OTHER, way_back.clone()).await,
            "{harness}"
        );
        let mut both = way_back;
        both["preview"] = json!(false);
        let applied = records.ask(MAIN, both).await;
        let receipt = json!({"commit_seq": tip + 2, "replayed": false});
        assert_eq!(applied["receipt"], receipt, "{harness}: {applied}");
        let verdicts = applied["dispositions"].as_array().unwrap();
        let steps = |verdict: &Value| {
            ["previous_disposition", "disposition"].map(|member| verdict[member].clone())
        };
        let steps: Vec<_> = verdicts.iter().map(steps).collect();
        let taken_back = json!([["active", "rejected"], ["rejected", "stale"]]);
        assert_eq!(json!(steps), taken_back, "{harness}: {applied}");
        for (memory, event, disposition, denied) in [
            ("mem-b", "explicit_reject", "rejected", false),
            ("mem-b", "mark_stale", "stale", false),
            ("mem-a", "explicit_reject", "rejected", false),
            ("mem-a", "mark_stale", "rejected", true),
        ] {
            let key = format!("{memory}-{event}");
            let answer = records.ask(MAIN, records.commit(&key, vec![mark(memory, event)]));
            let answer = answer.await;
            let verdict = &answer["dispositions"][0];
            assert_eq!(verdict["disposition"], disposition, "{harness}: {answer}");
            assert_eq!(verdict["denied"], denied, "{harness}: {answer}");
        }
        let mut cited = dispute("mark_stale");
        cited["object_id"] = json!("mem-note");
        let refused = json!({"state": {"kind": "invalid", "reason": "invalid_input"}});
        let cites = records.commit("cites", vec![cited]);
        assert_eq!(records.ask(MAIN, cites).await, refused, "{harness}");
        Open::Neither.set(&records);
        let unready = json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
        let late = records.commit("late", vec![mark("mem-note", "mark_stale")]);
        assert_eq!(records.ask(MAIN, late).await, unready, "{harness}");
    }
}

/// Every commit but one of the user's marks alone, and its preview, is refused on a route of a plugin whose memory is
/// off, in the same bytes whatever is wrong with it, with nothing written, also where the store holds its receipt and
/// where no store is open, and no reader of the store is taken. Another project's root is refused ahead of that. A `cli`
/// route answers as with memory on, where a body that does not parse is `invalid_params`.
/// Rejects a daemon that reports a body that does not parse as `invalid_params` there, one that judges a commit by one of
/// its operations, and one that takes a commit of no operation for one of marks alone.
#[tokio::test]
async fn every_other_commit_is_refused_where_memory_is_off() {
    const REFUSED: &str = r#"{"state":{"kind":"invalid","reason":"admission_policy"}}"#;
    for harness in ["pi", "opencode"] {
        let records = Records::with_memory_off(harness, OFF).await;
        records.approve("mem-b");
        let earlier = records.commit("earlier", vec![insertion("mem-earlier")]);
        let applied = records.ask(OTHER, earlier.clone()).await;
        assert_eq!(applied["receipt"]["replayed"], false, "{applied}");
        let beside = |other: Value| vec![mark("mem-a", "mark_stale"), other];
        let mut requests = vec![earlier];
        for (key, operations) in [
            ("none", vec![]),
            ("disputed", vec![dispute("mark_disputed")]),
            ("contradicts", vec![dispute("contradict")]),
            ("inserts", beside(insertion("mem-new"))),
            (
                "retires",
                beside(json!({"op": "retire_decision", "object_id": "mem-note"})),
            ),
            ("beside a dispute", beside(dispute("mark_disputed"))),
            (
                "behind a dispute",
                vec![dispute("mark_disputed"), mark("mem-a", "mark_stale")],
            ),
        ] {
            requests.push(records.commit(key, operations.clone()));
            requests.push(records.preview(key, operations));
        }
        for (event, _) in USERS_MARKS {
            let mut approved = mark("mem-a", event);
            approved["approval_object_id"] = json!("mem-b-approval");
            requests.push(records.commit("approved", vec![approved.clone()]));
            requests.push(records.preview("approved", vec![approved]));
        }
        let mut unknown = records.commit("unknown", vec![mark("mem-a", "mark_stale")]);
        unknown["unknown"] = json!(true);
        let mut previewed = unknown.clone();
        previewed["preview"] = json!(true);
        let (tip, registered) = (records.kernel.tip().unwrap(), records.registered());
        for request in [&unknown, &previewed] {
            assert_eq!(
                records.bytes(OTHER, request).await,
                "invalid_params",
                "{request}"
            );
        }
        assert_eq!(records.kernel.tip().unwrap(), tip, "{harness}");
        requests.extend([unknown, previewed]);
        requests.push(records.commit("unnamed", vec![json!({"op": "unknown_operation"})]));
        requests.push(records.request("kernel.commit", json!({})));
        for open in [Open::BothStores, Open::Neither] {
            open.set(&records);
            for request in &requests {
                let readers = records.readers();
                let answer = records.bytes(MAIN, request).await;
                assert_eq!(records.readers(), readers, "{harness}: {request}");
                assert_eq!(answer, REFUSED, "{harness}, {open:?}: {request}");
                let mut foreign = request.clone();
                foreign["project_root"] = json!("/another-project");
                let answer = records.ask(MAIN, foreign).await;
                assert_eq!(answer["state"]["reason"], "project_mismatch", "{request}");
            }
        }
        assert_eq!(records.kernel.tip().unwrap(), tip, "{harness}");
        assert_eq!(records.registered(), registered, "{harness}");
    }

    let records = Records::off_beside_on("cli", Some(OFF)).await;
    let unparsed = records.request("kernel.commit", json!({}));
    assert_eq!(records.bytes(MAIN, &unparsed).await, "invalid_params");
    for (key, operation) in [
        ("inserts", insertion("mem-new")),
        ("disputes", dispute("mark_disputed")),
        ("marks", mark("mem-note", "mark_stale")),
    ] {
        let written = records
            .ask(MAIN, records.commit(key, vec![operation]))
            .await;
        assert_eq!(written["receipt"]["replayed"], false, "{key}: {written}");
    }
}

/// The native request of a session of `harness` whose window holds `turns`, each an id, a role, and a text. Every
/// window length has a render configuration of its own, so each such pass renders and commits.
fn native_turns(harness: &str, turns: &[(&str, &str, &str)], member: Option<bool>) -> Value {
    let mut rows: Vec<Value> = Vec::new();
    for (index, (id, role, text)) in turns.iter().enumerate() {
        let at = 1_700_000_000_000 + index as u64;
        let content = json!([{ "type": "text", "text": text }]);
        rows.push(if harness == "pi" {
            let parent = rows.last().map_or(Value::Null, |row| row["id"].clone());
            json!({ "id": id, "type": "message", "parentId": parent, "message": {
                "role": role, "content": content, "timestamp": at, "usage": {}, "stopReason": "stop",
            } })
        } else {
            json!({ "info": { "id": id, "sessionID": "ses", "role": role, "time": { "created": at } },
                "parts": content })
        });
    }
    let base = format!("base-{}", turns.len());
    let mut request = if harness == "pi" {
        pi_request(&rows, &base)
    } else {
        transform_with(&rows, &base)
    };
    request["render_config"] = json!(base);
    if let Some(member) = member {
        request["memory_enabled"] = json!(member);
    }
    request
}

/// Marks the project's read report, which a served read clears, and tells whether one came since the last mark.
pub(super) fn read_since_mark(
    handler: &Handler,
    project: &crate::kernel_routes::ProjectBinding,
) -> bool {
    let marked = Observed::Withheld("no read behind this one".to_owned());
    let reads = handler.kernel.memory_read_report();
    reads.observe(project, marked).is_some()
}

/// On a route whose memory is on, a second pass renders behind one that composed the project's memory and recorded it.
/// With `memory_enabled` as `false` it composes no memory, reads no store, hands nothing to source capture or to the
/// capture queue, and leaves the use-outcome record as it was. With `true` or no member it does each of these, which
/// shows that every observer here sees one, and the two are served alike. A pass queues on a route of Pi alone.
#[tokio::test]
async fn a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing() {
    let config = DaemonConfig {
        memory_auto_capture: true,
        source_capture_enabled: true,
        ..default_test_config()
    };
    let turns = [
        ("a1b2c3d1", "user", "Run the suite."),
        ("a1b2c3d2", "assistant", "The suite passes."),
        ("a1b2c3d3", "user", "Cut the release."),
    ];
    for harness in ["pi", "opencode"] {
        let mut answers = Vec::new();
        for member in [None, Some(true), Some(false)] {
            let case = format!("{harness} {member:?}");
            let producer = Arc::new(ProducerState::default());
            let (handler, store, _dir, project) =
                handler_with_store_and_kernel(producer, config.clone()).await;
            let mut bound = binding_with_harness(project.to_str().unwrap(), harness, "ses");
            bound.config = config.clone();
            let memory_project = bound.kernel_project.clone();
            handler.bind_route(test_route(7), bound);
            let kernel = handler.kernel.kernel_store().unwrap();
            seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
            let records = || {
                kernel
                    .served_set(memory_project.digest(), harness, "ses")
                    .unwrap()
            };
            let queued = || {
                let status = store.memory_capture_status(&capture_key(&project)).unwrap();
                status.pending
            };
            let take_read = || read_since_mark(&handler, &memory_project);

            let first = pass(&handler, native_turns(harness, &turns[..1], None)).await;
            assert!(first.to_string().contains("Rule a."), "{case}: {first}");
            settle(&handler).await;
            let (recorded, sources) = (records(), report(&handler));
            assert_eq!(recorded.as_ref().map(Vec::len), Some(1), "{case}");
            assert_eq!(queued(), 0, "{case}");
            // The first pass's own read.
            take_read();

            let answer = pass(&handler, native_turns(harness, &turns, member)).await;
            assert_eq!(answer["action"], "HARD", "{case}: {answer}");
            settle(&handler).await;
            handler.tasks.close();
            handler.tasks.wait().await;
            let on = member != Some(false);
            assert_eq!(answer.to_string().contains("Rule a."), on, "{case}");
            assert_eq!(answer.get("project_memory").is_some(), on, "{case}");
            assert_eq!(take_read(), on, "{case}: the store");
            assert_eq!(records() != recorded, on, "{case}: the use-outcome record");
            assert_eq!(report(&handler) != sources, on, "{case}: source capture");
            let queues = i64::from(on && harness == "pi");
            assert_eq!(queued(), queues, "{case}: the capture queue");
            answers.push(answer);
        }
        assert_eq!(
            answers[0], answers[1],
            "{harness}: no member reads as `true`"
        );
    }
}

/// One window under one render configuration, so the member alone moves m0: the first pass that carries `false` rebuilds
/// it without the project's memory, a second rebuilds nothing, the first with no member brings the memory back, and a
/// second keeps it.
#[tokio::test]
async fn a_member_that_turns_memory_off_and_none_behind_it_each_rebuild_m0_once() {
    for harness in ["pi", "opencode"] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(producer, default_test_config()).await;
        let bound = binding_with_harness(project.to_str().unwrap(), harness, "ses");
        handler.bind_route(test_route(7), bound);
        seed_memories(
            &handler.kernel.kernel_store().unwrap(),
            &project,
            &[("mem-a", "Rule a.")],
        );
        let window = [("a1b2c3d1", "user", "Run the suite.")];
        let first = pass(&handler, native_turns(harness, &window, None)).await;
        assert!(first.to_string().contains("Rule a."), "{harness}: {first}");
        let epoch = json!("project_memory_epoch");
        for (step, member, action, reason, holds) in [
            ("the first `false`", Some(false), "HARD", &epoch, false),
            (
                "the second `false`",
                Some(false),
                "SOFT+",
                &Value::Null,
                false,
            ),
            ("no member", None, "HARD", &epoch, true),
            ("no member again", None, "SOFT+", &Value::Null, true),
        ] {
            let answer = pass(&handler, native_turns(harness, &window, member)).await;
            let case = format!("{harness}, {step}: {answer}");
            assert_eq!(answer["action"], action, "{case}");
            assert_eq!(&answer["materialize_reason"], reason, "{case}");
            assert_eq!(answer.to_string().contains("Rule a."), holds, "{case}");
            // The renderer had the switch itself, not only a pass with no read.
            let composed = store.load("ses").unwrap().meta;
            assert_eq!(composed.memory_disabled, !holds, "{case}");
        }
    }
}

/// On a route whose memory is off a pass takes no read of the store, with no member and with `memory_enabled` as
/// `true` alike. `a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing` sees that read on a route whose
/// memory is on.
#[tokio::test]
async fn a_pass_on_a_route_whose_memory_is_off_reads_no_store_whatever_it_carries() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", "ses");
    bound.config.memory_enabled = false;
    let memory_project = bound.kernel_project.clone();
    handler.bind_route(test_route(7), bound);
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    read_since_mark(&handler, &memory_project);
    for (turns, member) in [(1, None), (2, Some(true))] {
        let window = [
            ("a1b2c3d1", "user", "Run the suite."),
            ("a1b2c3d2", "assistant", "The suite passes."),
        ];
        let answer = pass(&handler, native_turns("pi", &window[..turns], member)).await;
        assert_eq!(answer["action"], "HARD", "{member:?}: {answer}");
        assert!(!read_since_mark(&handler, &memory_project), "{member:?}");
    }
}

/// With automatic injection off the summarizer's firing alone reads the project's memory. The firing of a pass that
/// carries `memory_enabled` as `false` takes no read, its prompt holds no memory and asks for no fact, and a fact that
/// its model returns all the same is not judged; the firing of the same pass with no member does each. One that carries
/// `stores_memory` as `false`, as behind a file that turns memory off in an open session, has such a prompt as well.
#[tokio::test]
async fn a_firing_of_a_pass_that_carries_memory_off_reads_no_memory_and_asks_for_no_fact() {
    for (member, reads, on) in [
        (None, true, true),
        (Some("memory_enabled"), false, false),
        (Some("stores_memory"), false, false),
    ] {
        let producer = Arc::new(ProducerState::default());
        *producer.next_fact.lock().unwrap() = Some("A fact nobody asked for.".to_owned());
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
        let mut bound = binding(project.to_str().unwrap(), "ses");
        bound.config.memory_auto_inject = false;
        let memory_project = bound.kernel_project.clone();
        handler.bind_route(test_route(7), bound);
        seed_memories(
            &handler.kernel.kernel_store().unwrap(),
            &project,
            &[("mem-a", "Rule a.")],
        );
        read_since_mark(&handler, &memory_project);
        let mut firing = request(big_messages());
        if let Some(member) = member {
            firing[member] = json!(false);
        }
        let answer = call_transform_request(&handler, firing).await;
        let fired = &answer["history_summarizer"]["fired"];
        assert_eq!(fired, true, "{member:?}: {answer}");
        wait_for_count(&producer.starts, 1).await;
        let prompt = producer.prompts.lock().unwrap()[0].clone();
        assert_eq!(
            read_since_mark(&handler, &memory_project),
            reads,
            "{member:?}"
        );
        assert_eq!(prompt.contains("Rule a."), on, "{member:?}: {prompt}");
        let asks = !prompt.contains("<fact_extraction>disabled</fact_extraction>");
        assert_eq!(asks, on, "{member:?}: {prompt}");
        wait_for_idle(&store).await;
        let run = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(run.last_failure, None, "{member:?}");
        let judgement = run.memory_reviewer_nonadmission.latest;
        assert_eq!(judgement.is_some(), on, "{member:?}: {judgement:?}");
    }
}

/// `null` is no boolean either: the consumer that has no reading leaves the member out.
#[tokio::test]
async fn a_pass_whose_memory_switch_is_no_boolean_is_refused() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    for value in [json!("false"), json!(0), Value::Null] {
        let mut body = request(vec![ck("m1", 1, "hello")]);
        body["memory_enabled"] = value.clone();
        match call_transform_outcome(&handler, body).await {
            PreparedOutcome::Error { code, .. } => assert_eq!(code, "bad_request", "{value}"),
            other => panic!("{value} was served: {other:?}"),
        }
        assert!(!store.has_cache_state("ses").unwrap(), "{value}");
    }
}

/// The operator's commit of one operation over a `cli` route of its own.
async fn operator_commit(handler: &Handler, project: &Path, key: &str, operation: Value) -> Value {
    let route = test_route(90);
    let identity = kernel_route_fixtures::route_identity(project, "cli", "operator");
    assert!(matches!(
        handler.bind(route, identity).await,
        BindOutcome::Accept
    ));
    let root = memory_store::canonical_root(project);
    let request =
        kernel_route_fixtures::commit_request(&root, "operator", key, vec![operation], Vec::new());
    let answer = answer_of(handler.dispatch_value(route, request).await);
    handler.unbind_route(route);
    answer
}

/// The operator's commit that archives the project, or ends its archive.
pub(super) async fn set_archive(handler: &Handler, project: &Path, archived: bool) -> Value {
    let operation =
        json!({"op": "archive_project", "operator_id": "operator-1", "archived": archived});
    let key = if archived { "archive" } else { "restore" };
    operator_commit(handler, project, key, operation).await
}

/// Archives the project and restores it, and answers the time of the restore.
pub(super) async fn restore_anew(handler: &Handler, project: &Path) -> i64 {
    for archived in [true, false] {
        set_archive(handler, project, archived).await;
    }
    let bindings = handler.bindings.lock().unwrap();
    bindings.restored_at_ms(&capture_key(project)).unwrap()
}

/// Holds the capture commit gate until a writer has asked the user's consent, then archives the project at the routes, and
/// restores it where `restored` says so, and lets the gate go. The writer stands between its look at the user's file and its
/// write meanwhile.
pub(super) fn acts_at_the_gate(
    handler: &mut Handler,
    project: &Path,
    restored: bool,
) -> std::thread::JoinHandle<()> {
    let (asks, asked) = std::sync::mpsc::channel();
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let file = core.capture_consent.clone();
    core.capture_consent = memory_capture::UserConsent::of(move || {
        let word = file.word();
        let _ = asks.send(());
        word
    });
    let (gate, bindings) = (
        Arc::clone(&core.capture_commit_gate),
        Arc::clone(&core.bindings),
    );
    let (kernel, digest) = (core.kernel.kernel_store().unwrap(), capture_key(project));
    let (holds, held) = std::sync::mpsc::channel();
    let restore = std::thread::spawn(move || {
        let _gate = gate.lock().unwrap();
        holds.send(()).unwrap();
        asked.recv().unwrap();
        kernel_routes::archive::tests::act_at_the_routes(&kernel, &digest, restored, &bindings);
    });
    held.recv().unwrap();
    restore
}

/// Has the harness's request and a pass's checkpoint wait at the capture commit gate while an act on the project is set at
/// the routes. Neither queues what was said ahead of it, and the request answers `expected`.
async fn waits_at_the_gate(restored: bool, expected: Value) {
    for by_request in [true, false] {
        let (mut handler, _producer, store, _dir, project) = session_over(Some(WHOLE)).await;
        let act = acts_at_the_gate(&mut handler, &project, restored);
        if by_request {
            let message = json!({"id": "u1", "role": "user", "text": "Use port 4321.", "created_at_ms": 1_000});
            let typed =
                json!({"method": "memory.capture", "session_id": "ses", "messages": [message]});
            let answer = tool_body(handler.dispatch_value(test_route(7), typed).await);
            assert_eq!(answer, expected);
        } else {
            let mut reply = capture_ingress("m1", "assistant", "Use port 4321.", 1);
            reply.ck.meta.created_at_ms = Some(1_000);
            let request = capture_transform_request(&[reply]);
            let pi = capture_binding(&project, "pi");
            let queued = handler.checkpoint_transform_sources(Arc::clone(&store), &pi, &request, 1);
            assert_eq!(queued.await, 0);
        }
        act.join().unwrap();
        assert_eq!(queued_texts(&store, &capture_key(&project)), [""; 0]);
    }
}

/// An intake that waits at the gate while a restore sets its time there goes by that time. Rejects one that takes the
/// floor ahead of the gate.
#[tokio::test]
async fn what_waits_at_the_gate_goes_by_the_restore_behind_it() {
    waits_at_the_gate(true, json!({"state": "accepted", "jobs": []})).await;
}

/// An intake that waits at the gate while the project is archived there stores nothing, and its request is refused as one
/// that comes behind the archive. Rejects one that goes by the user's look alone and queues under an archive.
#[tokio::test]
async fn what_waits_at_the_gate_meets_the_archive_behind_it() {
    waits_at_the_gate(false, json!({"state": "disabled"})).await;
}

/// A call for work that has had its first yes hands out nothing where an operator archives the project meanwhile, in its
/// claim, in its last look at the user's file or as it waits for the queue behind that: it answers as one that comes behind
/// the archive. It keeps no lease and counts no attempt, and behind the restore the message is handed out. Rejects a call
/// that asks for the archive at its start alone, and one that asks for it ahead of the queue.
#[tokio::test]
async fn a_call_for_work_that_an_archive_overtakes_hands_out_nothing() {
    for comes_in in ["the claim", "the last look", "the wait for the queue"] {
        let (mut handler, _producer, store, _dir, project) = session_over(Some(WHOLE)).await;
        let digest = capture_key(&project);
        let text = "Use port 4321 for staging.";
        let source = CaptureSource {
            project: &digest,
            harness: "pi",
            session_id: "ses",
            message_id: "u1",
            role: "user",
            text,
        };
        let hour_ms = 60 * 60 * 1000;
        store
            .enqueue_memory_capture(source, now_ms() - hour_ms)
            .unwrap();
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let (kernel, bindings) = (
            core.kernel.kernel_store().unwrap(),
            Arc::clone(&core.bindings),
        );
        let archives = Arc::new({
            let (once, digest) = (std::sync::Once::new(), digest.clone());
            move || {
                once.call_once(|| {
                    let act = kernel_routes::archive::tests::act_at_the_routes;
                    act(&kernel, &digest, false, &bindings);
                });
            }
        });
        if comes_in == "the claim" {
            core.native_capture.lock().unwrap().preparing_for_test = Some(archives);
        } else {
            let (file, queue) = (core.capture_consent.clone(), Arc::clone(&store));
            let asks = std::sync::atomic::AtomicUsize::new(0);
            core.capture_consent = memory_capture::UserConsent::of(move || {
                let word = file.word();
                if asks.fetch_add(1, std::sync::atomic::Ordering::SeqCst) != 1 {
                    return word;
                }
                if comes_in == "the last look" {
                    archives();
                    return word;
                }
                // The archive comes while the queue is held, and the call gets its answer from the queue behind that.
                let (holds, held) = std::sync::mpsc::channel();
                let (archives, queue) = (Arc::clone(&archives), Arc::clone(&queue));
                std::thread::spawn(move || {
                    let hold = queue.with_conn_for_test(|_| {
                        holds.send(()).unwrap();
                        // The call has this guard as it asks the queue.
                        while !queue.unread_captures_are_held() {
                            std::thread::sleep(Duration::from_millis(1));
                        }
                        archives();
                        Ok(())
                    });
                    hold.unwrap();
                });
                held.recv().unwrap();
                word
            });
        }
        let next =
            json!({"method": "memory.capture.next", "session_id": "ses", "model": "test/model"});
        let ask = async || tool_body(handler.dispatch_value(test_route(7), next.clone()).await);
        assert_eq!(ask().await, json!({"state": "disabled"}), "{comes_in}");
        let waits = store
            .pending_memory_captures(&digest, "pi", now_ms())
            .unwrap();
        let waits: Vec<_> = waits.iter().map(|job| (&*job.text, job.attempts)).collect();
        assert_eq!(waits, [(text, 0)], "{comes_in}");
        set_archive(&handler, &project, false).await;
        let offered = ask().await;
        assert_eq!(offered["state"], "work", "{offered}");
        assert!(offered.to_string().contains(text), "{offered}");
    }
}

/// What a pass's checkpoint passes over in a restored project is taken in another one, under the same session's id. Rejects
/// a memory of what was taken that holds for the session alone.
#[tokio::test]
async fn what_a_restored_project_passes_over_another_one_takes() {
    let (handler, _producer, store, dir, project) = session_over(Some(WHOLE)).await;
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    restore_anew(&handler, &project).await;
    let mut reply = capture_ingress("m1", "assistant", "Use port 4321.", 1);
    reply.ck.meta.created_at_ms = Some(1_000);
    let request = capture_transform_request(&[reply]);
    for (root, queued) in [(&project, 0), (&elsewhere, 1)] {
        let pi = capture_binding(root, "pi");
        let checkpoint = handler.checkpoint_transform_sources(Arc::clone(&store), &pi, &request, 1);
        assert_eq!(checkpoint.await, queued, "{root:?}");
    }
}

/// A harness's routes that were bound ahead of the archive answer each call of the table as routes whose memory is off,
/// read no store for it and store nothing, and behind the restore the same routes answer each as in the control. Rejects
/// a state that is joined for the kernel routes alone, and one that a Bind alone reads.
#[tokio::test]
async fn a_route_bound_ahead_of_an_archive_answers_as_one_whose_memory_is_off() {
    let records = Records::seeded().await;
    // Twice, as an operator runs it whom the first run told that its outcome is unknown.
    for _ in 0..2 {
        let archived = set_archive(&records.handler, &records.project, true).await;
        assert_eq!(archived["archive"]["state"], "archived", "{archived}");
    }
    let (stored, taken) = (records.stored(), records.readers());
    records.store.start_statement_work_ledger();
    let wrong = records.withheld(Open::BothStores).await;
    assert!(wrong.is_empty(), "{wrong:#?}");
    // What was read comes first, since the look at what is stored reads both stores.
    assert_eq!(records.readers(), taken);
    assert_eq!(records.store.take_statement_work(), Vec::new());
    assert_eq!(records.stored(), stored);

    let restored = set_archive(&records.handler, &records.project, false).await;
    assert_eq!(restored["archive"], json!({"state": "open"}), "{restored}");
    let wrong = records.reached().await;
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Under an archive a plugin's route refuses each of the user's marks as every other commit, a preview and a commit
/// alike, with nothing written, on a route that a file turns off and on one whose file leaves memory on. A mark that was
/// applied ahead of the archive is refused there too and is answered from its receipt behind the restore, where each
/// refused mark applies. The operator's three operations are refused on such a route, and more marks than a commit
/// carries are `invalid_params` as anywhere. The read that carries `user_list` gives the rows there and a read without it
/// the empty page. Rejects a daemon whose exception for the marks passes the archive.
#[tokio::test]
async fn the_users_marks_are_refused_under_an_archive() {
    const REFUSED: &str = r#"{"state":{"kind":"invalid","reason":"admission_policy"}}"#;
    for harness in ["pi", "opencode"] {
        let records = Records::off_beside_on(harness, Some(OFF)).await;
        let memories = USERS_MARKS.map(|(event, _)| (event, "Rule."));
        seed_memories(&records.kernel, &records.project, &memories);
        let ahead = records.commit("ahead", vec![mark("mem-a", "mark_stale")]);
        let applied = records.ask(MAIN, ahead.clone()).await;
        assert_eq!(
            applied["receipt"]["replayed"], false,
            "{harness}: {applied}"
        );
        let asked = records.read(json!({"user_list": true}));
        let stored = listed(&records.bytes(OTHER, &records.read(json!({}))).await);
        assert!(
            stored.contains(&"quarantine".to_owned()),
            "{harness}: {stored:?}"
        );

        let archived = set_archive(&records.handler, &records.project, true).await;
        assert_eq!(archived["archive"]["state"], "archived", "{archived}");
        let tip = records.kernel.tip().unwrap();
        let orders = [
            json!({"op": "erase_decision", "object_id": "mem-a", "operator_id": "operator"}),
            json!({"op": "erase_project", "operator_id": "operator"}),
            json!({"op": "archive_project", "operator_id": "operator", "archived": false}),
        ];
        for route in [MAIN, OTHER] {
            let case = format!("{harness}, route {route}");
            let mut refused = vec![ahead.clone()];
            for (event, _) in USERS_MARKS {
                refused.push(records.preview(event, vec![mark(event, event)]));
                refused.push(records.commit(event, vec![mark(event, event)]));
            }
            let order = |operation: &Value| records.commit("order", vec![operation.clone()]);
            refused.extend(orders.iter().map(order));
            for request in &refused {
                let answer = records.bytes(route, request).await;
                assert_eq!(answer, REFUSED, "{case}: {request}");
            }
            let many = vec![mark("mem-a", "mark_stale"); 257];
            let many = records.bytes(route, &records.commit("many", many)).await;
            assert_eq!(many, "invalid_params", "{case}");
            let rows = listed(&records.bytes(route, &asked).await);
            assert_eq!(rows, stored, "{case}");
            let plain = records.bytes(route, &records.read(json!({}))).await;
            assert_eq!(plain, EMPTY_PAGE, "{case}");
        }
        assert_eq!(records.kernel.tip().unwrap(), tip, "{harness}");

        let restored = set_archive(&records.handler, &records.project, false).await;
        assert_eq!(restored["archive"], json!({"state": "open"}), "{restored}");
        let replayed = records.ask(MAIN, ahead).await;
        assert_eq!(
            replayed["receipt"]["replayed"], true,
            "{harness}: {replayed}"
        );
        assert_eq!(
            replayed["dispositions"], applied["dispositions"],
            "{harness}"
        );
        for (event, disposition) in USERS_MARKS {
            let request = records.commit(event, vec![mark(event, event)]);
            let applied = records.ask(MAIN, request).await;
            let verdict = &applied["dispositions"][0];
            assert_eq!(verdict["disposition"], disposition, "{harness}: {applied}");
        }
    }
}

/// A session's notes stay served under an archive while the memory of its project is not, and the status that the user
/// asks for calls capture off for as long as the archive stands and no longer. Rejects an archive that withholds the
/// notes, and a status that goes by the user's file alone.
#[tokio::test]
async fn an_archive_withholds_no_note_and_the_status_tells_it() {
    let (handler, _producer, _store, _dir, project) = session_over(Some(WHOLE)).await;
    let tool =
        async |name: &str, arguments| tool_body(call_facade(&handler, name, arguments).await);
    let status = async || {
        let asked = json!({"method": "session.status", "session_id": "ses", "looks": true});
        tool_body(handler.dispatch_value(test_route(7), asked).await)
    };
    let words = "Ask about the staging port.";
    tool("eidnara_note", json!({"action": "write", "content": words})).await;
    let noted = tool("eidnara_note", json!({"action": "read"})).await;
    assert!(noted.to_string().contains(words), "{noted}");
    let memories = async || {
        let read = kernel_route_fixtures::read_request(&project, "ses", "explicit_search", None);
        let answer = tool_body(handler.dispatch_value(test_route(7), read).await);
        let rows = answer["rows"].as_array().cloned().expect("rows");
        rows.iter()
            .map(|row| row["object"]["object_id"].clone())
            .collect::<Vec<_>>()
    };
    let mut told = status().await;
    for (archived, says) in [(None, "on"), (Some(true), "off"), (Some(false), "on")] {
        if let Some(archived) = archived {
            set_archive(&handler, &project, archived).await;
        }
        let notes = tool("eidnara_note", json!({"action": "read"})).await;
        assert_eq!(notes, noted, "{archived:?}");
        let expected = if says == "off" { vec![] } else { vec!["mem-a"] };
        assert_eq!(memories().await, expected, "{archived:?}");
        told["capture"] = json!(says);
        assert_eq!(status().await, told, "{archived:?}");
    }
}

/// The refusals of an archive in their order, on a route that was opened under a link to the project: another project's
/// root, a Kernel that is not ready, more operations than a request may hold, the shape of the operation, and the
/// spelling of the root. Under an archive a Kernel that is not ready is told ahead of the archive, for `review.accept`
/// too. Each request breaks every later rule as well. Rejects a build that checks the operation ahead of the route.
#[tokio::test]
async fn an_archive_is_refused_for_its_route_ahead_of_its_shape() {
    let records = Records::seeded().await;
    let link = records.dir.path().join("link");
    std::os::unix::fs::symlink(&records.project, &link).unwrap();
    let identity = kernel_route_fixtures::route_identity(&link, "cli", "operator");
    let bound = records.handler.bind(test_route(OTHER), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    let tip = records.kernel.tip().unwrap();
    let ask = async |root: &Path, operator: &str, count: usize| {
        let operation = json!({"op": "archive_project", "operator_id": operator, "archived": true});
        let operations = vec![operation; count];
        let request =
            kernel_route_fixtures::commit_request(root, "operator", "key", operations, Vec::new());
        records.ask(OTHER, request).await
    };
    let invalid = |reason: &str| json!({"state": {"kind": "invalid", "reason": reason}});
    let foreign = Path::new("/another-project");
    let over = json!({"transport_error": "invalid_params",
        "message": "kernel.commit carries at most 256 operations"});
    assert_eq!(ask(foreign, " ", 257).await, invalid("project_mismatch"));
    assert_eq!(ask(&link, " ", 257).await, over);
    assert_eq!(ask(&link, " ", 1).await, invalid("invalid_input"));
    let spelled = ask(&link, "operator-1", 1).await;
    assert_eq!(spelled, invalid("project_mismatch"));
    assert_eq!(records.kernel.tip().unwrap(), tip);
    let root = memory_store::canonical_root(&records.project);
    let applied = ask(&root, "operator-1", 1).await;
    assert_eq!(applied["archive"]["state"], "archived", "{applied}");

    Open::Neither.set(&records);
    let unready = json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
    assert_eq!(ask(foreign, " ", 257).await, invalid("project_mismatch"));
    assert_eq!(ask(&link, " ", 257).await, unready);
    let accept = left_as_they_are(&records).swap_remove(0);
    assert_eq!(records.ask(MAIN, accept).await, unready);
}

/// The restore puts back what the files say and no more: a route that was opened over a file that turns memory off is
/// answered so behind it, and one that was opened ahead of that file stores nothing until the file is taken back. Rejects a
/// restore that turns memory on, and one that ends what the file took back.
#[tokio::test]
async fn a_restore_turns_no_memory_on_that_a_file_turns_off() {
    let records = Records::with_memory_off("pi", OFF).await;
    records.write_file(OFF);
    for (archived, state, pending) in [(true, "archived", 0), (false, "open", 1)] {
        let set = set_archive(&records.handler, &records.project, archived).await;
        assert_eq!(set["archive"]["state"], state, "{set}");
        // A request under the archive has looked at the files too, so the restore alone makes no route store.
        let bound = (records.handler.bindings.lock().unwrap())
            .get(&test_route(OTHER))
            .unwrap()
            .clone();
        assert!(!bound.config.stores_memory(), "archived {archived}");
        // The session's route that was opened with memory on shows that the act reached the project.
        assert_eq!(records.queued(OTHER).await["pending"], pending);
        let wrong = records.withheld(Open::BothStores).await;
        assert!(wrong.is_empty(), "archived {archived}: {wrong:#?}");
    }
    let request = records.commit("typed", vec![insertion("mem-typed")]);
    let refused = records.ask(OTHER, request.clone()).await;
    assert_eq!(refused["state"]["reason"], "admission_policy", "{refused}");
    records.write_file(WHOLE);
    let written = records.ask(OTHER, request).await;
    assert_eq!(written["state"]["kind"], "available", "{written}");
}

/// A pass on a route that was bound ahead of the archive composes the session without the project's memory, one on a
/// route that is bound behind it does so too, and the first one behind the restore brings it back. The log holds the
/// archive ahead of the operator's act, as behind a run that failed to read it back, and the act sets the routes all the
/// same. Rejects a state that the pass's own reading of the configuration does not meet, one that a Bind does not meet,
/// and an act that finds the state in the log and leaves the routes.
#[tokio::test]
async fn a_pass_under_an_archive_composes_no_memory() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let bound = binding_with_harness(project.to_str().unwrap(), "pi", "ses");
    handler.bind_route(test_route(7), bound);
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    let window = [("a1b2c3d1", "user", "Run the suite.")];
    let taken = handler
        .bindings
        .lock()
        .unwrap()
        .get(&test_route(7))
        .unwrap()
        .clone();
    for (archived, binds_anew) in [
        (None, false),
        (Some(true), false),
        (Some(true), true),
        (Some(false), false),
    ] {
        if binds_anew {
            handler.unbind_route(test_route(7));
            handler.bind_route(test_route(7), taken.clone());
        } else if let Some(archived) = archived {
            if archived {
                let digest = capture_key(&project);
                kernel_routes::archive::tests::log_archive(&kernel, &digest, "archived", 0);
            }
            set_archive(&handler, &project, archived).await;
        }
        let anew = handler.effective_config(&taken).memory_enabled;
        assert_eq!(
            anew,
            archived != Some(true),
            "a binding taken ahead: {archived:?}"
        );
        let answer = pass(&handler, native_turns("pi", &window, None)).await;
        let holds = archived != Some(true);
        let case = format!("{archived:?}: {answer}");
        assert_eq!(answer.to_string().contains("Rule a."), holds, "{case}");
        let composed = store.load("ses").unwrap().meta;
        assert_eq!(composed.memory_disabled, !holds, "{case}");
    }
}

/// The descriptor of the stores under `data`, and the Kernel's root there.
fn stores_under(data: &tempfile::TempDir) -> (StorageDescriptor, PathBuf) {
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    let StorageBackend::Sqlite { path } = &descriptor.backend else {
        panic!("the test's descriptor is SQLite's");
    };
    let root = kernel_routes::kernel_root_for(path);
    (descriptor, root)
}

/// The Kernel store under `data`, which no daemon opens while the test holds it.
async fn held_kernel(data: &tempfile::TempDir) -> kernel::KernelStore {
    reopen_kernel_after_restart(&stores_under(data).1).await
}

/// A daemon that begins to open the stores under `data`.
fn started(data: &tempfile::TempDir, config: DaemonConfig) -> Handler {
    let factory = Arc::new(TestProducerFactory {
        state: Arc::default(),
    });
    let resolver = Arc::new(MissingSessionResolver);
    let handler = Handler::with_producer_factory_config_resolver(factory, config, resolver);
    handler.begin_store_open(stores_under(data).0).unwrap();
    handler
}

async fn opened(is_open: impl Fn() -> bool) {
    let until = Instant::now() + Duration::from_secs(20);
    while !is_open() {
        assert!(Instant::now() < until, "the store opens");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// A route that was bound while the Kernel store was still closed is a route of an archived project once the store is
/// open. A message that is handed in before is queued, since nothing knows of the archive yet, and it waits: no request
/// for work hands it out, and the restore abandons it. In another project, which was restored, a message said ahead of the
/// restore is queued before the open and passed over behind it. Rejects a load that a later Bind alone meets, one of the
/// archives that stand alone, behind which a restart reads what was typed under an earlier one, and one that lets the queue
/// drain under the archive or behind it.
#[tokio::test]
async fn a_route_bound_ahead_of_the_stores_open_meets_the_stored_archive() {
    let data = tempfile::tempdir().unwrap();
    let project = data.path().join("project");
    std::fs::create_dir(&project).unwrap();
    let held = held_kernel(&data).await;
    let restored = data.path().join("restored");
    std::fs::create_dir(&restored).unwrap();
    for (root, state) in [
        (&project, "archived"),
        (&restored, "archived"),
        (&restored, "open"),
    ] {
        kernel_routes::archive::tests::log_archive(&held, &capture_key(root), state, 0);
    }

    let config = DaemonConfig {
        memory_auto_capture: true,
        ..default_test_config()
    };
    let handler = started(&data, config);
    let identity = kernel_route_fixtures::route_identity(&project, "pi", "ses");
    let bound = handler.bind(test_route(MAIN), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    let read = kernel_route_fixtures::read_request(&project, "ses", "explicit_search", None);
    let ask = async || answer_of(handler.dispatch_value(test_route(MAIN), read.clone()).await);
    let early = ask().await;
    assert_eq!(early["state"]["reason"], "store_starting", "{early}");
    opened(|| handler.store().is_some()).await;
    let capture = async |method: &str, member: &str, value: Value| {
        let request = json!({"method": method, "session_id": "ses", member: value});
        tool_body(handler.dispatch_value(test_route(MAIN), request).await)
    };
    let text = "Use port 4321 for staging.";
    let typed = json!([{"id": "u1", "role": "user", "text": text}]);
    let queued = capture("memory.capture", "messages", typed).await;
    assert_eq!(queued["state"], "accepted", "{queued}");
    let identity = kernel_route_fixtures::route_identity(&restored, "pi", "ses-2");
    let bound = handler.bind(test_route(OTHER), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    let said_early = async |id: &str| {
        let message = json!({"id": id, "role": "user", "text": text, "created_at_ms": 1_000});
        let request =
            json!({"method": "memory.capture", "session_id": "ses-2", "messages": [message]});
        tool_body(handler.dispatch_value(test_route(OTHER), request).await)
    };
    let early = said_early("u1").await;
    assert_eq!(early["jobs"].as_array().map(Vec::len), Some(1), "{early}");
    drop(held);
    opened(|| handler.kernel.state() == kernel_routes::KernelState::Ready).await;
    let behind = said_early("u2").await;
    assert_eq!(behind, json!({"state": "accepted", "jobs": []}));
    let behind = ask().await;
    assert_eq!(behind["state"]["kind"], "available", "{behind}");
    // The store's tip is 3, so a page at snapshot 0 is one that read no store.
    assert_eq!(
        (&behind["known_as_of"], &behind["rows"]),
        (&json!(0), &json!([]))
    );
    let next = async || capture("memory.capture.next", "model", json!("test/model")).await;
    assert_eq!(next().await, json!({"state": "disabled"}));
    let queue = handler.store().unwrap();
    let waits = queue.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(waits.pending, 1);
    set_archive(&handler, &project, false).await;
    let nothing = json!({"state": "ready", "pending": 0, "completed": 0, "failed": 0});
    assert_eq!(next().await, nothing);
}

/// What is typed while an operator has the project archived is refused, and behind the restore it is passed over for good
/// where the harness offers it again, also behind a second archive, as is what was said ahead of the archive and is offered
/// behind the restore for the first time; what is said behind the restore is queued. A message of another workspace that
/// is as old is queued, and so is one that a project's own no refused, once that file says yes. Rejects a state that stops
/// the reading and not the intake, a floor at the archive's time, one that stays at the first restore, one that covers the last archive or all of them and not
/// what came before, one that reads a message of the restore's own time or of none, one kept for the whole data root, one that
/// a project's own file sets too, and one that a harness is told of as of the user's own yes, or in its place.
#[tokio::test]
async fn what_is_typed_while_archived_is_not_read_into_memory_later() {
    /// Ahead of each archive of the test, and in the year 2100, behind each restore.
    const EARLY: i64 = 1_000;
    const LATE: i64 = 4_102_444_800_000;
    let typed = |port: u32| format!("Use port {port} for staging.");
    let replied = |port: u32| format!("Staging uses port {port}.");
    let request = |session: &str, port: u32, said_at_ms: Option<i64>| {
        let mut message = json!({"id": format!("u{port}"), "role": "user", "text": typed(port)});
        if let Some(at) = said_at_ms {
            message["created_at_ms"] = json!(at);
        }
        json!({"method": "memory.capture", "session_id": session, "messages": [message]})
    };
    // Taken with no id, and with no word on a change of the user's file.
    let passed_over = json!({"state": "accepted", "jobs": []});
    for archives in [true, false] {
        let (handler, _producer, store, dir, project) = session_over(Some(WHOLE)).await;
        let queued = || queued_texts(&store, &capture_key(&project));
        // By the harness's own request and by a pass's checkpoint.
        let offer = async |port, said_at_ms| {
            let asked = handler.dispatch_value(test_route(7), request("ses", port, said_at_ms));
            let answer = tool_body(asked.await);
            let reply = capture_ingress(&format!("m{port}"), "assistant", &replied(port), 1);
            let mut pass = serde_json::to_value(capture_transform_request(&[reply])).unwrap();
            if let Some(at) = said_at_ms {
                pass["native_messages"][0]["message"]["timestamp"] = json!(at);
            }
            let served = call_transform_request(&handler, pass).await;
            assert_eq!(served["status"], "ok", "{served}");
            handler.tasks.close();
            handler.tasks.wait().await;
            answer
        };
        let close = async |closed: bool| {
            if archives {
                set_archive(&handler, &project, closed).await;
            } else {
                let text = if closed { OFF } else { WHOLE };
                std::fs::write(project.join(".eidnara/eidnara.jsonc"), text).unwrap();
                bind_session(&handler, &project).await;
            }
        };
        close(true).await;
        let meanwhile = now_ms();
        assert_eq!(offer(4321, Some(meanwhile)).await["state"], "disabled");
        assert_eq!(queued(), [""; 0]);
        close(false).await;
        let again = offer(4321, Some(meanwhile)).await;
        if !archives {
            assert_eq!(again["state"], "accepted", "{again}");
            assert_eq!(queued(), [typed(4321), replied(4321)]);
            continue;
        }
        assert_eq!(again, passed_over);
        let restored_at = {
            let bindings = handler.bindings.lock().unwrap();
            bindings.restored_at_ms(&capture_key(&project))
        };
        assert!(restored_at >= Some(meanwhile));
        for (port, said_at_ms) in [(6543, Some(EARLY)), (7654, restored_at), (8765, None)] {
            assert_eq!(offer(port, said_at_ms).await, passed_over, "{port}");
        }
        assert_eq!(queued(), [""; 0]);
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        let identity = kernel_route_fixtures::route_identity(&elsewhere, "pi", "ses-2");
        let bound = handler.bind(test_route(OTHER), identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        let asked =
            handler.dispatch_value(test_route(OTHER), request("ses-2", 4321, Some(meanwhile)));
        assert_eq!(tool_body(asked.await)["state"], "accepted");
        assert_eq!(
            queued_texts(&store, &capture_key(&elsewhere)),
            [typed(4321)]
        );
        offer(5432, Some(LATE)).await;
        assert_eq!(queued(), [typed(5432), replied(5432)]);

        close(true).await;
        let between = now_ms();
        assert!(Some(between) > restored_at, "two commits lie between them");
        assert_eq!(offer(9876, Some(between)).await["state"], "disabled");
        close(false).await;
        for (port, said_at_ms) in [(4321, meanwhile), (9876, between)] {
            assert_eq!(offer(port, Some(said_at_ms)).await, passed_over, "{port}");
            for text in [typed(port), replied(port)] {
                assert!(!queued().contains(&text), "{text}");
            }
        }
        // The user's own yes, which came at 1 and is still to be told, is told with its own time.
        let mark = memory_store::CaptureMark {
            on_since_ms: Some(1),
            is_untold: true,
            ..Default::default()
        };
        store.keep_capture_mark(mark).unwrap();
        let told = json!({"state": "accepted", "jobs": [], "came_on_ms": 1});
        assert_eq!(offer(4321, Some(meanwhile)).await, told);
    }
}

/// A delete of the project between the archive and the restore leaves the restore its time: what was typed under the
/// archive is passed over where the harness offers it again behind the restore, by its own request and by a pass's
/// checkpoint. Rejects a delete that takes the archive with the project's records, behind which a restore sets no time.
#[tokio::test]
async fn what_is_typed_while_archived_stays_unread_behind_a_delete_and_the_restore() {
    let (handler, _producer, store, _dir, project) = session_over(Some(WHOLE)).await;
    let offer = async |said_at_ms: i64| {
        let text = "Use port 4321 for staging.";
        let message =
            json!({"id": "u1", "role": "user", "text": text, "created_at_ms": said_at_ms});
        let typed = json!({"method": "memory.capture", "session_id": "ses", "messages": [message]});
        let answer = tool_body(handler.dispatch_value(test_route(7), typed).await);
        let reply = capture_ingress("m1", "assistant", "Staging uses port 4321.", 1);
        let mut pass = serde_json::to_value(capture_transform_request(&[reply])).unwrap();
        pass["native_messages"][0]["message"]["timestamp"] = json!(said_at_ms);
        let served = call_transform_request(&handler, pass).await;
        assert_eq!(served["status"], "ok", "{served}");
        handler.tasks.close();
        handler.tasks.wait().await;
        answer
    };
    set_archive(&handler, &project, true).await;
    let meanwhile = now_ms();
    assert_eq!(offer(meanwhile).await["state"], "disabled");
    let delete = json!({"op": "erase_project", "operator_id": "operator-1"});
    let deleted = operator_commit(&handler, &project, "delete", delete).await;
    // The delete has taken the project's records. This handler has no data home, so it cannot tell of a projection.
    assert_eq!(deleted["erase"]["cause"], "search_projection", "{deleted}");
    let restored = set_archive(&handler, &project, false).await;
    assert_eq!(restored["archive"]["state"], "open", "{restored}");
    let passed_over = json!({"state": "accepted", "jobs": []});
    assert_eq!(offer(meanwhile).await, passed_over);
    assert_eq!(queued_texts(&store, &capture_key(&project)), [""; 0]);
}

/// A message that waited at the archive is handed out behind the restore. One that was first queued while the project was
/// archived, as a route that was bound ahead of the Kernel store's open can queue one, is abandoned there: it goes to
/// nobody, and no status counts it. One of another workspace waits on, and so does one that is queued behind the restore
/// where the restore is sent again. Rejects a state that drops what waited, a restore that reads in what was queued under
/// the archive, and one that abandons for the whole data root or on a repeat.
#[tokio::test]
async fn what_waited_before_the_archive_is_kept_until_the_restore() {
    const HOUR_MS: i64 = 60 * 60 * 1000;
    let (handler, _producer, store, dir, project) = session_over(Some(WHOLE)).await;
    let elsewhere = dir.path().join("elsewhere");
    let queue = |project: &Path, session_id: &str, id: &str, text: &str, at_ms: i64| {
        let source = CaptureSource {
            project: &capture_key(project),
            harness: "pi",
            session_id,
            message_id: id,
            role: "user",
            text,
        };
        let queued = store.enqueue_memory_capture(source, at_ms).unwrap();
        assert!(matches!(queued, CaptureEnqueue::Accepted { .. }), "{id}");
    };
    let ask = async |request| tool_body(handler.dispatch_value(test_route(7), request).await);
    let next = json!({"method": "memory.capture.next", "session_id": "ses", "model": "test/model"});
    let (waited, inside) = ("Use port 4321 for staging.", "Use port 5432 for staging.");
    queue(&project, "ses", "u1", waited, now_ms() - HOUR_MS);
    let archived = set_archive(&handler, &project, true).await;
    let archived_at = archived["archive"]["at_ms"].as_i64().unwrap();
    queue(&project, "ses", "u2", inside, archived_at);
    queue(&elsewhere, "ses-2", "u2", inside, archived_at);
    assert_eq!(ask(next.clone()).await["state"], "disabled");

    set_archive(&handler, &project, false).await;
    let handed_out = ask(next).await.to_string();
    assert!(handed_out.contains(waited), "{handed_out}");
    assert!(!handed_out.contains(inside), "{handed_out}");
    let counts = async || {
        let request = json!({"method": "memory.capture.status", "session_id": "ses"});
        let status = ask(request).await;
        [status["pending"].clone(), status["failed"].clone()]
    };
    assert_eq!(counts().await, [1, 0]);
    let others = store.memory_capture_status(&capture_key(&elsewhere));
    assert_eq!(others.unwrap().pending, 1);

    let later = "Use port 6543 for staging.";
    queue(&project, "ses", "u3", later, now_ms());
    set_archive(&handler, &project, false).await;
    assert_eq!(counts().await, [2, 0]);
}

/// A daemon starts over an archive that its log holds while the Kernel store is still closed. Until the store opens, a
/// folding subagent and a folding session whose lineage anchor fails its check are served the block that they stored
/// ahead of the archive, on every profile, and an ordinary pass of an additive session is not. The next pass of each
/// route serves no memory with no new bind, also where it still defers, and a restore serves the sessions theirs again.
/// Rejects a load that a later Bind alone meets, and one that a pass which defers passes over.
#[tokio::test]
async fn a_stored_block_is_served_behind_a_start_until_the_archive_is_known() {
    let data = tempfile::tempdir().unwrap();
    let project = data.path().join("project");
    std::fs::create_dir(&project).unwrap();
    // The session's name, its profile, whether it folds, whether it is a subagent's, and whether a pass is served the
    // stored block while the Kernel store is closed.
    let sessions = [
        ("subagent", "owned-llmrunner", true, true, true),
        ("pi", "pi", true, false, true),
        ("opencode", "opencode-aisdk", true, false, true),
        ("claude", "claude-code-anthropic", true, false, true),
        ("additive", "pi", false, false, false),
    ];
    let bind_all = |handler: &Handler| {
        for (channel, (session, _, folds, ..)) in (20..).zip(sessions) {
            let mut bound = binding(project.to_str().unwrap(), session);
            if !folds {
                bound.config.model_chain.clear();
            }
            handler.bind_route(test_route(channel), bound);
        }
    };
    let window: Vec<_> = (1..=4)
        .map(|ordinal| {
            ck(
                &format!("m{ordinal}"),
                ordinal,
                &format!("prompt {ordinal}"),
            )
        })
        .collect();
    let answers = async |handler: &Handler, boundaries: &[Value]| {
        let mut answers = Vec::new();
        for (index, (session, profile, _, subagent, _)) in sessions.into_iter().enumerate() {
            // A window begins at the boundary that it names.
            let boundary = boundaries.get(index).cloned().unwrap_or_default();
            let start = window.iter().position(|sent| boundary["mid"] == sent.mid);
            let window = &window[start.unwrap_or(0)..];
            let mut request = request_with_usage(window.to_vec(), 1_000, 200_000);
            request["session_id"] = json!(session);
            request["serializer_profile"] = json!(profile);
            request["is_subagent"] = json!(subagent);
            request["boundary"] = boundary;
            let native = match profile {
                "pi" => Some(pi_native_window(window)),
                "opencode-aisdk" => Some(opencode_native_window(window)),
                _ => None,
            };
            if let Some(native) = native {
                request.as_object_mut().unwrap().remove("messages");
                request["native_messages"] = json!(native);
            }
            let channel = 20 + u16::try_from(index).unwrap();
            let answer = call_transform_request_on_channel(handler, channel, request).await;
            assert_eq!(answer["status"], "ok", "{session}: {answer}");
            answers.push(answer);
        }
        answers
    };
    let holds = |answers: &[Value]| -> Vec<bool> {
        let held = |answer: &Value| answer.to_string().contains("Rule a.");
        answers.iter().map(held).collect()
    };
    let deferred = |answers: &[Value]| {
        for answer in &answers[1..4] {
            assert_eq!(answer["action"], "SOFT+", "{answer}");
            let reason = &answer["materialize_reason"];
            assert_eq!(reason, "lineage_anchor_mismatch", "{answer}");
        }
    };

    let handler = started(&data, default_test_config());
    opened(|| handler.store().is_some()).await;
    opened(|| handler.kernel.state() == kernel_routes::KernelState::Ready).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    bind_all(&handler);
    let store = handler.store().unwrap();
    for (session, ..) in &sessions[1..4] {
        let summary = stored_comp(1, 1, 2, "m2", "Built the walls.");
        store.replace_history_segments(session, &[summary]).unwrap();
    }
    let stored = answers(&handler, &[]).await;
    assert_eq!(holds(&stored), [true; 5], "{stored:#?}");
    let boundaries: Vec<_> = stored
        .iter()
        .map(|answer| answer["boundary"].clone())
        .collect();
    for (session, ..) in &sessions[1..4] {
        let loaded = store.load(session).unwrap();
        let mut meta = loaded.meta;
        meta.descent_completed = true;
        store
            .commit(session, loaded.row_version, &loaded.core, &meta)
            .unwrap();
    }
    handler.shutdown().await.unwrap();
    drop((kernel, store, handler));

    let held = held_kernel(&data).await;
    kernel_routes::archive::tests::log_archive(&held, &capture_key(&project), "archived", 0);
    let handler = started(&data, default_test_config());
    opened(|| handler.store().is_some()).await;
    bind_all(&handler);
    let early = answers(&handler, &boundaries).await;
    assert_ne!(handler.kernel.state(), kernel_routes::KernelState::Ready);
    assert_eq!(
        holds(&early),
        sessions.map(|session| session.4),
        "{early:#?}"
    );
    deferred(&early);
    drop(held);
    opened(|| handler.kernel.state() == kernel_routes::KernelState::Ready).await;
    let known = answers(&handler, &boundaries).await;
    assert_eq!(holds(&known), [false; 5], "{known:#?}");
    deferred(&known);
    set_archive(&handler, &project, false).await;
    let restored = answers(&handler, &boundaries).await;
    // The subagent, whose window is the same, began no block anew.
    assert_eq!(holds(&restored[1..]), [true; 4], "{restored:#?}");
}

/// A pass that read the project's memory ahead of an archive serves it all the same, and the failed command of its window
/// is refused where it is written and not judged for good: under the archive a pass serves no memory and stores no fact,
/// and behind the restore one does both, since the command bears a time behind it. Rejects a write that goes by the pass's
/// own reading of the switch, and a refusal that settles the call.
#[tokio::test]
async fn an_archive_recalls_no_pass_under_way_and_refuses_its_failed_command() {
    let config = DaemonConfig {
        memory_auto_capture: true,
        ..failure_config()
    };
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), config.clone()).await;
    let handler = Arc::new(handler);
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", "s1");
    bound.config = config;
    handler.bind_route(test_route(MAIN), bound);
    let mut request = failed_command_request();
    for row in request["native_messages"].as_array_mut().unwrap() {
        row["message"]["timestamp"] = json!(now_ms() + 30 * 60 * 1000);
    }
    let serve = || {
        let (handler, request) = (Arc::clone(&handler), request.clone());
        tokio::spawn(async move {
            let answer = call_transform_request(&handler, request).await;
            assert_eq!(answer["status"], "ok", "{answer}");
            answer.to_string().contains("Rule a.")
        })
    };
    let judged = || opened(|| handler.tasks.is_empty());
    let rows = async || {
        served_memory_rows(&handler, (MAIN, "s1"), &project)
            .await
            .len()
    };

    let (mut writing, hold) = BlockingGate::new();
    let hold = Mutex::new(Some(hold));
    handler.failure_memo.lock().unwrap().before_commit = Some(Arc::new(move || {
        let hold = hold.lock().unwrap().take();
        if let Some(hold) = hold {
            hold();
        }
    }));
    let (mut read, hold) = BlockingGate::new();
    *handler.after_transform_commit.lock().unwrap() = Some(hold);
    let early = serve();
    read.wait_entered().await;
    writing.wait_entered().await;
    let archived = set_archive(&handler, &project, true).await;
    assert_eq!(archived["archive"]["state"], "archived", "{archived}");
    drop((read, writing));
    assert!(
        early.await.unwrap(),
        "the pass that read ahead of the archive"
    );
    judged().await;

    assert!(!serve().await.unwrap(), "a pass under the archive");
    judged().await;
    set_archive(&handler, &project, false).await;
    assert_eq!(rows().await, 1, "the rule alone");
    assert!(serve().await.unwrap(), "a pass behind the restore");
    judged().await;
    assert_eq!(rows().await, 2, "the rule and the failed command");
}

/// The user's file of the table with memory turned off in it, over an `auto_capture` that stays on.
const USERS_NO: &str = r#"{"history_summarizer": {"model": "test/model"}, "memory": {"enabled": false, "auto_capture": true},
    "memory_reviewer": {"enabled": true, "classifier": "test/classifier"}}"#;

/// Whether the call of this row of the table stores something for memory or has a memory reviewed.
fn stores(row: &str) -> bool {
    ["1 ", "3", "7", "8", "9"]
        .iter()
        .any(|stores| row.starts_with(stores))
}

impl Records {
    /// Sends each call of the table that `picks` takes once over its route, and lists the answers that are not those of a
    /// route whose memory is on, or off where `off` says so.
    async fn unlike(&self, off: bool, picks: impl Fn(&str) -> bool) -> Vec<String> {
        let mut wrong = Vec::new();
        for call in answered_without_the_store(self) {
            if picks(call.row) {
                let (member, stated) = if off { call.off } else { call.on };
                let answer = self.ask(call.route, call.request).await;
                if answer.pointer(member) != Some(&stated) {
                    wrong.push(format!("{}, off {off}: {answer}", call.row));
                }
            }
        }
        wrong
    }
}

/// A route of Pi or OpenCode that was opened while memory was on refuses, from the first request on behind a file that
/// turns memory off, the project's or the user's own, or that is emptied, each call that stores something for memory or
/// has one reviewed, as a route does that was opened behind the file, and nothing is stored. What only reads is answered as
/// before: the session keeps the project's memory. So is what takes a memory out, whose reason is not kept. Once the file is taken back the same calls are answered as in the
/// control. Rejects a daemon that keeps the switch of the bind, one that an earlier no keeps off for good, and one that
/// takes the project's memory from the session.
#[tokio::test]
async fn an_open_session_stores_nothing_behind_a_file_that_turns_memory_off() {
    let mut wrong = Vec::new();
    for (harness, own, no) in [
        ("pi", false, OFF),
        ("pi", false, EMPTIED),
        ("pi", true, USERS_NO),
        ("opencode", false, OFF),
    ] {
        let records = Records::seeded().await;
        if harness != "pi" {
            records.bind(harness).await;
        }
        let user = records.dir.path().join("user/.eidnara/eidnara.jsonc");
        let write = |text: &str| match own {
            true => std::fs::write(&user, text).unwrap(),
            false => records.write_file(text),
        };
        let typed = json!([{"id": "u2", "role": "user", "text": "Use port 5432 for staging."}]);
        let typed = records.request("memory.capture", json!({"messages": typed}));
        let commit = records.commit("typed", vec![insertion("mem-typed")]);
        write(no);
        let stored = records.stored();
        let mut found = records.unlike(true, stores).await;
        for (request, answer) in [
            (&typed, json!({"state": "disabled"})),
            (
                &commit,
                json!({"state": {"kind": "invalid", "reason": "admission_policy"}}),
            ),
        ] {
            let answered = records.ask(MAIN, request.clone()).await;
            if answered != answer {
                found.push(format!("{}: {answered}", request["method"]));
            }
        }
        if records.stored() != stored {
            found.push(format!("stored {stored:?}, then {:?}", records.stored()));
        }
        // The control runs on routes of Pi, whose uploads and requests the table holds.
        if harness == "pi" {
            found.extend(records.unlike(false, |row| !stores(row)).await);
            write(if own { EVERY_FEATURE } else { WHOLE });
            found.extend(records.unlike(false, stores).await);
            for (request, member) in [(typed, "/state"), (commit, "/state/kind")] {
                let answered = records.ask(MAIN, request).await;
                let state = answered.pointer(member).cloned().unwrap_or_default();
                if state != "accepted" && state != "available" {
                    found.push(format!("taken back: {answered}"));
                }
            }
            // What takes a memory out stores nothing, so the open session goes on with it. Where a file is emptied, the
            // whole one before it stands in by now.
            write(if own { USERS_NO } else { OFF });
            let retire = json!({"op": "retire_decision", "object_id": "mem-typed"});
            let erase =
                json!({"op": "erase_decision", "object_id": "mem-typed", "operator_id": "made"});
            for (key, operations, kind) in [
                (
                    "beside",
                    vec![retire.clone(), insertion("mem-beside")],
                    "invalid",
                ),
                ("retired", vec![retire], "available"),
                ("erased", vec![erase], "available"),
            ] {
                let mut commit = records.commit(key, operations);
                commit["intent"]["cause"] = json!("Maria has left the team.");
                let answered = records.ask(MAIN, commit).await;
                if answered["state"]["kind"] != kind {
                    found.push(format!("{key}: {answered}"));
                }
            }
            let causes = "SELECT COUNT(*) FROM commit_log WHERE cause LIKE '%Maria%'";
            let kept: i64 = rusqlite::Connection::open(records.kernel.db_path_for_test())
                .unwrap()
                .query_row(causes, [], |row| row.get(0))
                .unwrap();
            if kept != 0 {
                found.push("the log keeps the reason of an archive".to_owned());
            }
        }
        let run = |row| format!("{no:?}, {harness}: {row}");
        wrong.extend(found.into_iter().map(run));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What an open session hands in and is given behind each no of the project's file, and behind the file that is whole
/// again. The user's file turns capture and source capture on. Each pass has one more exchange in its window. The session
/// has the project's memory in each pass. A no to memory ends the sources and the queue; one to capture or to promotion ends
/// the queue alone. Rejects a look that reads one of the three switches and not the others, a pass that goes by the bind,
/// and one that takes the block away.
#[tokio::test]
async fn an_open_sessions_pass_stores_nothing_that_the_projects_file_refuses() {
    const NO_PROMOTION: &str = r#"{"memory": {"auto_promote": false}}"#;
    for harness in ["pi", "opencode"] {
        for (no, keeps_sources) in [(OFF, false), (NO_CAPTURE, true), (NO_PROMOTION, true)] {
            let (handler, _producer, store, dir, project) = session_over(None).await;
            let consents = r#"{"history_summarizer": {"model": "test/model"}, "source_capture": {"enabled": true}}"#;
            std::fs::write(dir.path().join("user/.eidnara/eidnara.jsonc"), consents).unwrap();
            let identity = kernel_route_fixtures::route_identity(&project, harness, "ses");
            let bound = handler.bind(test_route(MAIN), identity).await;
            assert!(matches!(bound, BindOutcome::Accept));
            let mut turns = vec![("a1b2c3d1", "user", "Run the suite.")];
            pass(&handler, native_turns(harness, &turns, None)).await;
            settle(&handler).await;
            for (text, is_on, more) in [
                (
                    no,
                    false,
                    [
                        ("a1b2c3d2", "assistant", "Staging uses port 4321."),
                        ("a1b2c3d3", "user", "Cut it."),
                    ],
                ),
                (
                    WHOLE,
                    true,
                    [
                        ("a1b2c3d4", "assistant", "Production uses port 80."),
                        ("a1b2c3d5", "user", "Tag it."),
                    ],
                ),
            ] {
                let case = format!("{harness}, {no}, then {text}");
                std::fs::write(project.join(".eidnara/eidnara.jsonc"), text).unwrap();
                // The pass comes ahead of each other request, so its own look decides.
                turns.extend(more);
                let sources = report(&handler);
                let answer = pass(&handler, native_turns(harness, &turns, None)).await;
                settle(&handler).await;
                assert!(answer.to_string().contains("Rule a."), "{case}: {answer}");
                // Pi's pass offers the assistant's texts: behind the file that is whole again each one that the window holds.
                handler.tasks.close();
                handler.tasks.wait().await;
                handler.tasks.reopen();
                let queue = store.memory_capture_status(&capture_key(&project)).unwrap();
                let replies = if is_on && harness == "pi" { 2 } else { 0 };
                assert_eq!(queue.pending, replies, "{case}: the pass's queue");
                let keeps = is_on || keeps_sources;
                assert_eq!(report(&handler) != sources, keeps, "{case}: source capture");
                let typed = json!({"method": "memory.capture", "session_id": "ses", "messages": [
                    {"id": more[1].0, "role": "user", "text": more[1].2},
                ]});
                let answer = handler.dispatch_value(test_route(MAIN), typed).await;
                let state = if is_on { "accepted" } else { "disabled" };
                assert_eq!(tool_body(answer)["state"], state, "{case}");
                let asked = json!({"method": "session.status", "session_id": "ses", "looks": true});
                let status = handler.dispatch_value(test_route(MAIN), asked).await;
                let says = if is_on { "on" } else { "off" };
                assert_eq!(tool_body(status)["capture"], says, "{case}");
            }
        }
    }
}

/// A pass that carries `stores_memory` as `false` has the project's memory and hands nothing to the queue or to source
/// capture, over files that turn nothing off, and a later one without the member does. Rejects a member that turns memory
/// off for the session, and one that outlasts its pass.
#[tokio::test]
async fn a_pass_that_stores_no_memory_keeps_the_sessions_block() {
    let config = DaemonConfig {
        memory_auto_capture: true,
        source_capture_enabled: true,
        ..default_test_config()
    };
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), config.clone()).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", "ses");
    bound.config = config;
    handler.bind_route(test_route(7), bound);
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    let turns = [
        ("a1b2c3d1", "user", "Run the suite."),
        ("a1b2c3d2", "assistant", "The suite passes."),
        ("a1b2c3d3", "user", "Cut the release."),
    ];
    for (window, member, queued) in [(2, Some(false), 0), (3, None, 1)] {
        let sources = report(&handler);
        let mut request = native_turns("pi", &turns[..window], None);
        if let Some(member) = member {
            request["stores_memory"] = json!(member);
        }
        let answer = pass(&handler, request).await;
        settle(&handler).await;
        handler.tasks.close();
        handler.tasks.wait().await;
        handler.tasks.reopen();
        assert!(
            answer.to_string().contains("Rule a."),
            "{member:?}: {answer}"
        );
        assert_eq!(report(&handler) != sources, member.is_none(), "{member:?}");
        let status = store.memory_capture_status(&capture_key(&project)).unwrap();
        assert_eq!(status.pending, queued, "{member:?}");
    }
}

/// A binding of the portable contract keeps the configuration of its Bind, as the contract's section on Bind states: a
/// file that turns memory off behind it leaves the route of a gateway, whose harness is `cli`, and that of any other
/// harness than Pi and OpenCode as they were. Rejects a look that reaches such a route.
#[tokio::test]
async fn a_gateways_route_keeps_the_switch_of_its_bind() {
    for harness in ["cli", "another-harness"] {
        let records = Records::seeded().await;
        records.bind(harness).await;
        records.write_file(OFF);
        let commit = records.commit("typed", vec![insertion("mem-typed")]);
        let written = records.ask(MAIN, commit).await;
        assert_eq!(
            written["state"]["kind"], "available",
            "{harness}: {written}"
        );
        // The queue knows no harness beside the three.
        if harness == "cli" {
            let typed = json!([{"id": "u2", "role": "user", "text": "Use port 5432 for staging."}]);
            let typed = records.request("memory.capture", json!({"messages": typed}));
            let queued = records.ask(MAIN, typed).await;
            assert_eq!(queued["state"], "accepted", "{queued}");
        }
    }
}

/// Files that do not answer, as on a disk that hangs, hold a request of an open session for the bound of a look and no
/// longer, and what it hands in is refused with the cause, since nobody can tell whether one of them says no. A memory of
/// the agent's is refused as well, and a status that the user asks for says that nobody can tell. A further
/// request waits for no look of its own while that one hangs, and a session of another project is served meanwhile. Once the
/// files answer, the same route takes messages again. Rejects a look that takes no answer for a yes, one that waits for
/// good, one that keeps the route off behind it, one that takes back capture alone, and a refusal or a status that reads
/// as the user's own no.
#[tokio::test]
async fn an_open_session_whose_files_do_not_answer_stores_nothing() {
    const BOUND: Duration = Duration::from_millis(300);
    let (mut handler, _producer, store, dir, project) = session_over(None).await;
    let hangs = Arc::new(AtomicBool::new(false));
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared");
    let (read, disk, slow) = (
        Arc::clone(&core.tier_reader),
        Arc::clone(&hangs),
        memory_store::canonical_root(&project),
    );
    core.tier_reader = Arc::new(move |root, held| {
        // It ends by itself, so that a check that fails meanwhile ends the test.
        let until = Instant::now() + Duration::from_secs(30);
        while root == Some(&*slow) && disk.load(Ordering::SeqCst) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        read(root, held)
    });
    core.open_load_bound = BOUND;
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let identity = kernel_route_fixtures::route_identity(&elsewhere, "pi", "ses-2");
    let bound = handler.bind(test_route(OTHER), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    let hands_in = async |route: u16, id: &str| {
        let session = if route == OTHER { "ses-2" } else { "ses" };
        let typed = json!({"method": "memory.capture", "session_id": session, "messages": [
            {"id": id, "role": "user", "text": "Use port 4321 for staging."},
        ]});
        let began = Instant::now();
        let answer = tool_body(handler.dispatch_value(test_route(route), typed).await);
        (answer, began.elapsed())
    };
    assert_eq!(hands_in(MAIN, "u1").await.0["state"], "accepted");
    hangs.store(true, Ordering::SeqCst);
    // A read stores nothing, so it asks the files nothing.
    let surface = "explicit_search";
    let read = kernel_route_fixtures::read_request(&project, "ses", surface, None);
    let read = tool_body(handler.dispatch_value(test_route(MAIN), read).await);
    assert_eq!(read["rows"].as_array().unwrap().len(), 1, "{read}");
    assert!(handler.open_loads.lock().unwrap().is_empty());
    let unanswered = json!({"state": "disabled", "unanswered": true});
    let (answer, waited) = hands_in(MAIN, "u2").await;
    assert_eq!(answer, unanswered);
    assert!(waited >= BOUND && waited < 5 * BOUND, "{waited:?}");
    let (answer, waited) = hands_in(MAIN, "u3").await;
    assert_eq!(answer, unanswered);
    assert!(waited < 5 * BOUND, "{waited:?}");
    assert_eq!(hands_in(OTHER, "u4").await.0["state"], "accepted");
    let status = json!({"method": "session.status", "session_id": "ses", "looks": true});
    let status = handler.dispatch_value(test_route(MAIN), status).await;
    assert_eq!(tool_body(status)["capture"], "unanswered");
    let typed = vec![insertion("mem-typed")];
    let commit = kernel_route_fixtures::commit_request(&project, "ses", "typed", typed, Vec::new());
    let refused = handler.dispatch_value(test_route(MAIN), commit).await;
    assert_eq!(tool_body(refused)["state"]["reason"], "admission_policy");
    hangs.store(false, Ordering::SeqCst);
    // The look that hung ends now.
    while !handler.open_loads.lock().unwrap().is_empty() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let queued = || store.memory_capture_status(&capture_key(&project)).unwrap();
    let before = queued().pending;
    assert_eq!(hands_in(MAIN, "u2").await.0["state"], "accepted");
    assert_eq!(
        queued().pending,
        before + 1,
        "what was refused is taken now"
    );
}

/// The project of an open session is moved away behind its no, and another one that says nothing stands at its path. Its
/// files say nothing of the session's own project, so nothing is stored by them, and the session's reads stay those of its
/// project. Rejects a look that takes what it finds at the path for the project's word.
#[tokio::test]
async fn another_project_at_the_path_of_an_open_sessions_own_turns_nothing_on() {
    let records = Records::seeded().await;
    records.write_file(OFF);
    let (moved, other) = (
        records.project.with_extension("moved"),
        records.project.with_extension("other"),
    );
    let refused = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
    let commit = |key| records.commit(key, vec![insertion(key)]);
    assert_eq!(records.ask(MAIN, commit("mem-1")).await, refused);
    std::fs::rename(&records.project, &moved).unwrap();
    std::fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(&other, &records.project).unwrap();
    assert_eq!(records.ask(MAIN, commit("mem-2")).await, refused);
    std::fs::remove_file(&records.project).unwrap();
    std::fs::rename(&moved, &records.project).unwrap();
    records.write_file(WHOLE);
    let stored = records.ask(MAIN, commit("mem-3")).await;
    assert_eq!(stored["state"]["kind"], "available", "{stored}");
}

/// A wrap-up whose `stores_memory` is no boolean is refused ahead of its run, since it can be a no that nobody can read.
/// Rejects one that takes it for a member that is not there.
#[tokio::test]
async fn a_wrapup_refuses_a_stores_memory_that_is_no_boolean() {
    let (handler, producer, _store, _dir, _project) = session_over(Some(WHOLE)).await;
    for says in [json!("false"), json!(0), Value::Null] {
        let wrapup =
            json!({"method": "session.wrapup", "session_id": "ses", "stores_memory": says});
        let refused = handler.dispatch_value(test_route(MAIN), wrapup).await;
        assert_eq!(error_code(refused), "bad_request", "{says}");
    }
    assert!(producer.prompts.lock().unwrap().is_empty());
}

/// Two looks at one project's files can end in the other order than they began, and the one that began first has read the
/// older text: behind the later one it changes nothing. Rejects a route that goes by the look that ended last.
#[test]
fn an_earlier_look_changes_nothing_behind_a_later_one() {
    let mut bindings = RouteBindings::default();
    let bound = binding_with_harness("/project", "pi", "ses");
    bindings.insert(test_route(MAIN), bound);
    let seq = bindings.by_route[&test_route(MAIN)].seq;
    let on = DaemonConfig::default();
    let off = DaemonConfig {
        memory_enabled: false,
        ..on.clone()
    };
    let mut stores_behind = |began: Instant, files: Option<&DaemonConfig>| {
        bindings.follow((test_route(MAIN), seq), began, files);
        let bound = bindings.get(&test_route(MAIN)).unwrap();
        bound.config.stores_memory()
    };
    let [first, second, third] = [0, 1, 2].map(|n| Instant::now() + Duration::from_secs(n));
    assert!(!stores_behind(second, Some(&off)));
    assert!(!stores_behind(first, Some(&on)));
    assert!(stores_behind(third, Some(&on)));
    assert!(stores_behind(second, None), "silence of before that");
}

/// A session that is held for its keys passes the gate of capture, and the look at the user's file keeps it out for as
/// long as the models named there are asked under other keys. The project's no to capture closes the gate for it too while
/// it is open, and the gate is as before once the no is gone. Rejects a route that takes that no for the one of its keys.
#[test]
fn a_session_held_for_its_keys_obeys_the_projects_no_to_capture() {
    let mut bound = binding_with_harness("/project", "pi", "ses");
    bound.config = DaemonConfig::default();
    bound.config.keep_text_from_models();
    let (yes, no) = (
        DaemonConfig::default(),
        DaemonConfig {
            memory_auto_capture: false,
            ..DaemonConfig::default()
        },
    );
    for (files, passes) in [(&yes, true), (&no, false), (&yes, true)] {
        bound.config.taken_back = config::TakenBack::by(Some(files));
        assert_eq!(memory_capture::capture_enabled(&bound), passes);
    }
}
