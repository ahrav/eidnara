//! What a person's connection is refused where the daemon runs under a user of its own, through the real dispatch.

use host_runtime::person::{Caller, OPERATOR_ONLY};

use super::*;

/// The answer to `request`, or the code of its error.
async fn answer(handler: &Handler, caller: Caller, request: &Value) -> Result<Value, String> {
    let body = serde_json::to_vec(request).unwrap();
    let pool = TestPool::unbounded();
    let meter = ResidentMeter::new(&pool);
    let runner = transform_unit::DetachedRunner::default();
    let probe = lane_probe(&body);
    let entry = PassEntry {
        caller,
        core: &handler.core,
        route: test_route(7),
        probe: probe.as_ref(),
        meter: &meter,
        runner: &runner,
        clock: transform_unit::PassClock::now(),
    };
    match handler.dispatch_body(&entry, &body).await.1 {
        PreparedOutcome::Error { code, message } => {
            // The host puts `internal_error` in the place of a longer one.
            assert!(message.len() < 4_000, "{code}");
            Err(code)
        }
        outcome => Ok(tool_body(outcome)),
    }
}

/// The error code of the answer to `request`, or nothing where it is no error.
async fn code(handler: &Handler, caller: Caller, request: &Value) -> Option<String> {
    answer(handler, caller, request).await.err()
}

fn commit(operations: &[Value]) -> Value {
    json!({
        "method": "kernel.commit", "session_id": "ses", "operation_key": "k", "digest": "ab".repeat(32),
        "operations": operations,
    })
}

#[tokio::test]
async fn a_person_gives_none_of_the_operators_commands_and_no_unknown_one() {
    let (handler, _store, _dir, _project) =
        handler_with_store_and_kernel(Arc::new(ProducerState::default()), default_test_config())
            .await;
    let mut closed = [
        "authority.prepare",
        "diagnostics",
        "echo",
        "health",
        "kernel.project.export",
        "manifest.get",
        "memory_classifier.run_task",
        "review.accept",
        "search.lifecycle.abandon",
        "search.lifecycle.disable",
        "search.lifecycle.rebuild",
        "search.lifecycle.recover",
        "search.lifecycle.status",
        "a.command.of.tomorrow",
        "KERNEL.READ",
        "",
        // Each of these is a person's at another place: an operation of a commit, one of the control channel, a target.
        "insert_decision",
        "host.status",
        "context",
        &"x".repeat(5_000),
    ]
    .map(|method| json!({ "method": method, "session_id": "ses" }))
    .to_vec();
    // The other word for a method, a tool, and a method that hides an open one behind it.
    closed.push(json!({ "kind": "echo" }));
    closed.push(json!({ "name": "a_tool_of_tomorrow", "arguments": {} }));
    closed.push(
        json!({ "method": "echo", "kind": "status", "name": "eidnara_search", "arguments": {} }),
    );
    let harmless = json!({ "op": "retire_decision", "object_id": "o" });
    for operation in [
        json!({ "op": "erase_decision", "object_id": "o", "operator_id": "x" }),
        json!({ "op": "erase_project", "operator_id": "x" }),
        json!({ "op": "archive_project", "operator_id": "x", "archived": true }),
        json!({ "op": "archive_project", "operator_id": "x", "archived": false }),
        json!({ "op": "an_operation_of_tomorrow" }),
        // A method is no operation, though a person may give it as one.
        json!({ "op": "transform" }),
        // The decoder takes the name of an operation from the head of an array as well.
        json!(["erase_decision", "o", "x"]),
        json!(["erase_project", "x"]),
        json!(["archive_project", "x", true]),
        json!("erase_project"),
        json!({ "operator_id": "x" }),
    ] {
        closed.push(commit(std::slice::from_ref(&operation)));
        let mut kind = commit(std::slice::from_ref(&operation));
        kind["kind"] = kind.as_object_mut().unwrap().remove("method").unwrap();
        closed.push(kind);
        closed.push(commit(&[harmless.clone(), operation]));
    }
    for request in &closed {
        let refused = code(&handler, Caller::Person, request).await;
        assert_eq!(refused.as_deref(), Some(OPERATOR_ONLY), "{request}");
        let own = code(&handler, Caller::Operator, request).await;
        assert_ne!(own.as_deref(), Some(OPERATOR_ONLY), "{request}");
    }
}

/// Of two whole commits, each of which the store takes, a person gives the one that stores and not the one that erases.
#[tokio::test]
async fn a_persons_commit_is_stored_and_their_erase_changes_nothing() {
    use kernel_route_fixtures::{MEMORY_DOMAIN, commit_request};

    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::new(ProducerState::default()), default_test_config())
            .await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let of = |key: &str, operation| commit_request(&project, "ses", key, vec![operation], vec![]);
    let spec = json!({
        "decision_id": "mem-a-decision", "object_id": "mem-a", "domain_id": MEMORY_DOMAIN,
        "decision_kind": "PROJECT_RULES", "payload": {"summary": "Keep it.", "rationale": ""},
        "source_id": "mem-a-lineage", "source_revision": 1,
    });
    let empty = kernel.tip().unwrap();
    let insert = of("insert", json!({"op": "insert_decision", "spec": spec}));
    let stored = answer(&handler, Caller::Person, &insert).await.unwrap();
    assert_eq!(stored["state"]["kind"], "available", "{stored}");
    let tip = kernel.tip().unwrap();
    assert_ne!(tip, empty, "the commit is stored");

    for (key, erase) in [
        (
            "object",
            json!({"op": "erase_decision", "object_id": "mem-a", "operator_id": "me"}),
        ),
        ("array", json!(["erase_decision", "mem-a", "me"])),
    ] {
        let erase = of(key, erase);
        let refused = code(&handler, Caller::Person, &erase).await;
        assert_eq!(refused.as_deref(), Some(OPERATOR_ONLY), "{key}");
        assert_eq!(kernel.tip().unwrap(), tip, "{key}");
    }
    let erase = json!({"op": "erase_decision", "object_id": "mem-a", "operator_id": "me"});
    let erased = answer(&handler, Caller::Operator, &of("object", erase))
        .await
        .unwrap();
    assert_eq!(erased["state"]["kind"], "available", "{erased}");
    assert_ne!(kernel.tip().unwrap(), tip, "the operator's erase is taken");
}

/// The commands that the plugins, the command line and the gateway send, read from their sources.
#[tokio::test]
async fn a_person_gives_each_command_that_a_session_sends() {
    let (handler, _store, _dir, _project) =
        handler_with_store_and_kernel(Arc::new(ProducerState::default()), default_test_config())
            .await;
    let methods = "agent_drops.append guidance.get kernel.artifact.ingest.begin kernel.artifact.ingest.finish \
        kernel.artifact.ingest.page kernel.chain kernel.egress.decide kernel.eligibility.batch kernel.project.show \
        kernel.read memory.capture memory.capture.drop memory.capture.next memory.capture.status memory.capture.submit \
        memory.review.classify.next memory.review.classify.submit note.evaluation.abandon note.evaluation.complete \
        note.evaluation.heartbeat note.evaluation.next note.evaluation.register note.evaluation.renew \
        note.evaluation.unregister retrieval.apply retrieval.confirm retrieval.prepare retrieval.query \
        review.candidates review.list review.read review.use_outcome session.delete session.flush session.recomp \
        session.status session.wrapup state_sync status todo_state.set transform transform.ack transform.boundary \
        transform.nack";
    let methods = methods
        .split_whitespace()
        .map(|method| json!({ "method": method, "session_id": "ses" }));
    let tools = [
        "eidnara_memory",
        "eidnara_note",
        "eidnara_reduce",
        "eidnara_search",
    ]
    .map(|tool| json!({ "name": tool, "arguments": {} }));
    let operations = [
        "disposition",
        "insert_decision",
        "insert_observation",
        "refer_reference",
        "retire_decision",
        "retire_reference",
        "supersede_decision",
    ]
    .map(|op| commit(&[json!({ "op": op })]));
    for request in methods.chain(tools).chain(operations) {
        let answer = code(&handler, Caller::Person, &request)
            .await
            .unwrap_or_default();
        let unknown = [
            OPERATOR_ONLY,
            "unrecognized_request_shape",
            "facade_envelope_not_supported",
        ];
        assert!(!unknown.contains(&&*answer), "{request}: {answer}");
    }
}
