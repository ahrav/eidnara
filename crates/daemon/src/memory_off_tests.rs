//! What a session stores and what its wrap-up asks for, where the daemon cannot read a configuration file whole or reads
//! one that turns memory off, and what each other call of such a route answers. The route is opened as the host opens
//! one, over the project's own file on disk.

use super::use_outcome_writer_tests::seed_memories;
use super::*;
use crate::memory_reviewer::classifier_wire::{NEXT, SUBMIT};

/// The project's own file as a refused write leaves it, as one that sets nothing, and as one that turns memory off.
const EMPTIED: &str = "";
const WHOLE: &str = "{}";
const OFF: &str = r#"{"memory": {"enabled": false}}"#;

/// Opens the Pi session's route at `project` as the host opens one, in the place of the route it had.
async fn bind_session(handler: &Handler, project: &Path) {
    let identity = kernel_route_fixtures::route_identity(project, "pi", "ses");
    let bound = handler.bind(test_route(7), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
}

/// A Pi session's route in a project whose own file holds `text`, or that has none, under a user's file that names a model and turns
/// capture on. The project holds one verified memory.
async fn session_over(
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
/// not: a gate that asks promotion alone queues both there.
#[tokio::test]
async fn a_session_over_an_emptied_file_queues_nothing_for_capture() {
    for (text, state, pending) in [
        (WHOLE, "accepted", [1, 2]),
        (OFF, "disabled", [0, 0]),
        (EMPTIED, "disabled", [0, 0]),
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
    assert!(!offered.contains("5432"), "{offered}");
}

/// A wrap-up of a session that Eidnara already folds, over a file that is emptied at the route's open and still at the
/// wrap-up: its prompt holds no project memory and asks for no fact, and a fact that the producer returns all the same is
/// dropped. The file that reads is the control that a wrap-up here does all three: its fact passes the check and is
/// turned away for want of a reviewer alone. A session that is new to the daemon has no wrap-up over such a file.
#[tokio::test]
async fn a_wrapup_over_an_emptied_file_composes_no_memory_and_asks_for_no_fact() {
    for (text, on) in [(WHOLE, true), (EMPTIED, false)] {
        let (handler, producer, store, _dir, _project) = session_over(Some(text)).await;
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.eidnara_folds = Some(true);
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        *producer.next_fact.lock().unwrap() = Some("[s1:0-7] A rule of the session.".to_owned());
        let wrapup = json!({"method": "session.wrapup", "session_id": "ses"});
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
}

impl Records {
    /// Writes the records and binds both routes over no project file, so memory is on for them.
    async fn seeded() -> Self {
        use kernel_route_fixtures as fixtures;
        let (handler, _producer, store, dir, project) = session_over(None).await;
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
                                 could not read one whole (its log names the file).";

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
        let mut wrong = Vec::new();
        for call in answered_without_the_store(self) {
            let answer = self.ask(call.route, call.request).await;
            if answer.pointer(call.on.0) != Some(&call.on.1) {
                wrong.push(format!("{}: {answer}", call.row));
            }
        }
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
/// stores, also where a route of the same session was opened later with memory off. The answers of the calls that ask
/// nothing of the switch are returned for each set of open stores.
async fn over_the_whole_file() -> Vec<Value> {
    let records = Records::seeded().await;
    records.write_file(WHOLE);
    records.bind("pi").await;
    records.write_file(OFF);
    records.bind_route(OTHER, "pi").await;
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
        assert_eq!(answer["decision"], json!({"refused": reason}), "{answer}");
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
