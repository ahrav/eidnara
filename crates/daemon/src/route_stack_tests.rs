//! Each route of the handler on a thread whose stack is smaller than a test's own, so a route whose own call outgrows it
//! is named here and does not abort another route's test. Every row but the direct lane's also pays for the frame of the
//! `match`: where that one grows, by an arm that is awaited in place, the small pass aborts first, since it has the
//! least room.

use super::*;

/// Over the largest need of a row, 464 KiB, and under the 768 KiB that a small pass takes where the `match` awaits each
/// route in place. Both are of an unoptimized x86-64 build.
const STACK: usize = 576 * 1024;

/// Every name that `dispatch_value_with_inbound_bytes` matches. A new route is added by hand.
const ROUTES: [&str; 72] = [
    "health",
    "status",
    "diagnostics",
    "authority.status",
    "authority.prepare",
    "authority.seed",
    "authority.drain.begin",
    "authority.drain.step",
    "authority.drain.finish",
    "authority.drain_seed",
    "authority.drain_memories",
    "authority.drain_notes",
    "authority.drain_history_segments",
    "authority.drain_reconcile",
    "authority.drain_verify",
    "authority.drain_flip",
    "authority.drain_finish",
    "guidance.get",
    "manifest.get",
    "memory.capture.next",
    "memory.capture.submit",
    "memory.capture",
    memory_reviewer::classifier_wire::NEXT,
    memory_reviewer::classifier_wire::SUBMIT,
    "memory.capture.status",
    "memory.capture.drop",
    "memory_classifier.run_task",
    "transform",
    "transform.boundary",
    "state_sync",
    "agent_drops.append",
    "note.evaluate",
    "note.evaluation.register",
    "note.evaluation.heartbeat",
    "note.evaluation.unregister",
    "note.evaluation.next",
    "note.evaluation.renew",
    "note.evaluation.complete",
    "note.evaluation.abandon",
    "transform.ack",
    "transform.nack",
    "todo_state.set",
    "session.flush",
    "session.recomp",
    "session.status",
    "session.delete",
    "session.wrapup",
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
    query_route::OPERATION,
    edit_receipts::PREPARE,
    edit_receipts::APPLY,
    edit_receipts::CONFIRM,
    memory_reviewer::wire::LIST,
    memory_reviewer::wire::READ,
    memory_reviewer::wire::ACCEPT,
    memory_reviewer::wire::USE_OUTCOME,
    contradiction_candidates::read::CANDIDATES,
    search_lifecycle_wire::STATUS,
    search_lifecycle_wire::REBUILD,
    search_lifecycle_wire::DISABLE,
    search_lifecycle_wire::RECOVER,
    search_lifecycle_wire::ABANDON,
    "echo",
];

/// Runs `call` to its answer on a thread named `name`. An overflow aborts the process, and the line that it prints
/// names the thread.
fn answer_of<F: Future<Output = PreparedOutcome>>(
    name: &str,
    call: impl FnOnce() -> F + Send,
) -> Result<Value, String> {
    let run = || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        match runtime.block_on(call()) {
            PreparedOutcome::Response(bytes) => Ok(serde_json::from_slice(&bytes).unwrap()),
            PreparedOutcome::Error { code, .. } => Err(code),
            PreparedOutcome::Streamed => panic!("{name} streamed its answer"),
        }
    };
    let small = std::thread::Builder::new()
        .name(name.to_owned())
        .stack_size(STACK);
    std::thread::scope(|scope| small.spawn_scoped(scope, run).unwrap().join().unwrap())
}

/// Two whole calls, since the smallest body ends at the decode, the transform's direct lane, the facade, and each name of
/// the `match` with a body that reaches its arm. Rejects a `match` that awaits the large routes in place, also one that
/// is itself in a box. A box made in the arm without `on_heap` passes: the small pass then takes 560 KiB.
#[tokio::test(flavor = "multi_thread")]
async fn every_route_answers_on_a_small_stack() {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    let handler = &handler;
    for (channel, session) in [(7, "ses"), (8, "direct")] {
        let bound = binding_with_harness(project.to_str().unwrap(), PI_HARNESS, session);
        handler.bind_route(test_route(channel), bound);
    }
    let dispatched = |name: &str, request: Value| {
        answer_of(name, || {
            handler.dispatch_value_for_test(test_route(7), request)
        })
    };
    let window = |session: &str| {
        let mut window = request(vec![ck("m1", 1, "made"), ck("m2", 2, "up")]);
        window["session_id"] = json!(session);
        handler.test_client_prepare_request(window)
    };
    let served = dispatched("a small pass", window("ses")).unwrap();
    assert_eq!(served["status"], "ok", "{served}");
    let direct = window("direct");
    let runner = transform_unit::DetachedRunner::default();
    let served = answer_of("the direct lane", || {
        handler.handle_transform_with_runner(test_route(8), direct, &runner)
    })
    .unwrap();
    assert_eq!(served["status"], "ok", "{served}");

    let operation = json!({ "op": "insert_decision", "spec": { "decision_id": "dec-made", "object_id": "mem-made",
        "domain_id": "memory", "decision_kind": "CONSTRAINTS", "payload": { "summary": "made up", "rationale": "" },
        "source_id": "eidnara_memory", "source_revision": 1 } });
    let commit = json!({ "method": "kernel.commit", "session_id": "ses", "project_root": project,
        "intent": { "producer": "plugin", "operation_key": "made", "request_digest": "a".repeat(64), "actor": "assistant", "cause": "made" },
        "tokens": [], "operations": [operation], "source_kind": "assistant" });
    let applied = dispatched("an applied commit", commit).unwrap();
    assert_eq!(applied["state"]["kind"], "available", "{applied}");

    let read = json!({ "name": "eidnara_note", "arguments": { "action": "read" } });
    let read = dispatched("the facade", read).unwrap();
    assert_eq!(read["isError"], false, "{read}");
    for route in ROUTES {
        let answer = dispatched(route, json!({ "method": route }));
        assert_ne!(
            answer,
            Err("unrecognized_request_shape".to_owned()),
            "{route}"
        );
    }
}
