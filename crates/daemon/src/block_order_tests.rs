//! Draining the capture queue triggers judging. In `<project-memory>`, the budget admits other lasting rows before rows marked `Episode`.

use std::collections::HashMap;

use super::memory_auto_delivery_tests::{body, capture, classed};
use super::*;
use crate::block_order::{self, Mark};
use crate::canonical_memory::CanonicalMemory;

const WRITER: u16 = 61;
const SWITCHED_OFF: u16 = 62;
const NO_CHAIN: u16 = 63;
const MODEL: &str = "custom-native/model";
const CHAIN_MODEL: &str = "test/model";

const DB_SCHEMA: &str = "Run the migration check before every schema change, and when it reports a pending migration write that migration first, because the staging database is rebuilt from the migration files every night and a schema change with no migration behind it is gone by the next morning.";
const RETRY_LOOP: &str = "That retry loop is fine as it is, so leave the three attempts and the fixed delay alone in this change, since the upload client it wraps already backs off on its own and a second backoff on top of it would only make a failed upload take longer to report.";
const TEST_NAMES: &str = "Name integration test files after the module they cover.";

fn capture_config() -> DaemonConfig {
    DaemonConfig {
        memory_auto_capture: true,
        ..default_test_config()
    }
}

fn bind(handler: &Handler, channel: u16, project: &Path, session: &str, config: DaemonConfig) {
    handler.bind_route(
        test_route(channel),
        SessionBinding {
            config,
            ..binding_with_harness(project.to_str().unwrap(), "pi", session)
        },
    );
}

async fn project() -> (Handler, Arc<ProducerState>, tempfile::TempDir, PathBuf) {
    let state = Arc::new(ProducerState::default());
    let (handler, _store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&state), capture_config()).await;
    bind(&handler, WRITER, &project, "writer", capture_config());
    (handler, state, dir, project)
}

fn stated(quote: &str) -> String {
    format!("User stated: {quote}")
}

async fn state(handler: &Handler, id: &str, quote: &'static str) {
    capture(handler, WRITER, "writer", &[(id, "user", quote)], |_, _| {
        vec![classed(quote, "lasting")]
    })
    .await;
}

fn convention(index: usize) -> String {
    format!("Convention {index} of the project.")
}

fn convention_id(index: usize) -> String {
    format!("mem_{index:032x}")
}

fn seed(handler: &Handler, project: &Path, indexes: std::ops::Range<usize>) {
    let bound = scope(project);
    let key = format!("seed-{}-{}", indexes.start, indexes.end);
    handler
        .kernel
        .kernel_store()
        .unwrap()
        .commit(kernel_route_fixtures::intent(&key), |envelope| {
            kernel_route_fixtures::ensure_domain(envelope, "memory")?;
            let (mut ready, mut domains, mut refusal) = (false, HashSet::new(), None);
            kernel_routes::commit::ensure_scope(
                envelope,
                &bound,
                &mut ready,
                &mut domains,
                &mut refusal,
            )?;
            for index in indexes {
                let id = convention_id(index);
                envelope.insert_decision(kernel_route_fixtures::memory_decision_spec(
                    &id,
                    &bound.scope_id(),
                    "PROJECT_RULES",
                    &convention(index),
                ))?;
                kernel_route_fixtures::verify_decision(envelope, &id)?;
            }
            Ok(String::new())
        })
        .unwrap();
}

async fn next(handler: &Handler, channel: u16, session: &str) -> Value {
    let request = json!({"method": "memory.capture.next", "session_id": session, "model": MODEL});
    body(
        handler
            .handle_native_capture_next(test_route(channel), &request)
            .await,
    )
}

async fn drained_next(handler: &Handler) {
    let reply = next(handler, WRITER, "writer").await;
    assert_eq!(reply["state"], "ready", "{reply}");
    assert_eq!(reply["pending"], 0, "{reply}");
    assert!(reply.get("lease").is_none(), "{reply}");
}

async fn settle(handler: &Handler) {
    handler.tasks.close();
    tokio::time::timeout(Duration::from_secs(20), handler.tasks.wait())
        .await
        .unwrap();
    handler.tasks.reopen();
}

fn script(state: &ProducerState, text: &str) {
    state
        .await_results
        .lock()
        .unwrap()
        .push_back(Ok(ProducerOutput {
            text: text.to_owned(),
            length_capped: false,
            model: None,
        }));
}

fn attempts(state: &ProducerState) -> Vec<ProducerAttempt> {
    state.attempts.lock().unwrap().clone()
}

fn connects(state: &ProducerState) -> usize {
    state.connects.load(Ordering::SeqCst)
}

fn numbered(statements: &[String]) -> String {
    statements
        .iter()
        .enumerate()
        .map(|(index, statement)| format!("{}. {statement}\n", index + 1))
        .collect()
}

fn scope(project: &Path) -> kernel_routes::ProjectBinding {
    kernel_routes::ProjectBinding::new(project)
}

fn stored_marks(handler: &Handler, project: &Path) -> HashMap<String, Mark> {
    let store = handler.kernel.kernel_store().unwrap();
    block_order::marks(&store, &scope(project), store.tip().unwrap()).unwrap()
}

fn delivered(handler: &Handler, project: &Path, budget: f64) -> Vec<CanonicalMemory> {
    let scope = scope(project);
    let rows = canonical_memory::read_project_memory(&handler.kernel, &scope, "reader", budget)
        .rows()
        .to_vec();
    assert_eq!(
        canonical_memory::read_project_facts(&handler.kernel, &scope, "reader", budget).rows(),
        rows,
        "both reads order the lasting rows alike"
    );
    rows
}

fn contents(rows: &[CanonicalMemory]) -> Vec<String> {
    let mut contents: Vec<String> = rows.iter().map(|row| row.content.clone()).collect();
    contents.sort_unstable();
    contents
}

fn sorted<const N: usize>(mut statements: [String; N]) -> [String; N] {
    statements.sort_unstable();
    statements
}

const MORE_STATEMENTS: &str = "further statements of the user";
const MORE_WORK: &str = "further work the user left open";

fn facts_and_element(rows: &[CanonicalMemory]) -> (Vec<String>, Vec<String>) {
    let (element, facts): (Vec<_>, Vec<_>) = rows
        .iter()
        .filter(|row| row.category != memory_render::CURRENT_WORK_SECTION)
        .cloned()
        .partition(|row| row.category == memory_render::ALSO_IN_MEMORY_SECTION);
    (
        contents(&facts),
        element.into_iter().map(|row| row.content).collect(),
    )
}

fn id_of(rows: &[CanonicalMemory], quote: &str) -> String {
    let content = stated(quote);
    rows.iter()
        .find(|row| row.content == content)
        .unwrap_or_else(|| panic!("{quote}: {rows:?}"))
        .object_id
        .clone()
}

const UNBOUNDED: f64 = 1_000_000.0;

fn two_of_three(all: &[CanonicalMemory]) -> f64 {
    let (_, unspent) = m0_compose::trim_memories_to_budget(
        all,
        UNBOUNDED,
        crate::token_cache::cached_estimate_tokens,
    );
    UNBOUNDED - unspent as f64 - 1.0
}

#[tokio::test]
async fn a_row_marked_episode_is_admitted_after_the_other_lasting_rows() {
    let (handler, _state, _dir, project) = project().await;
    state(&handler, "m1", DB_SCHEMA).await;
    state(&handler, "m2", RETRY_LOOP).await;
    state(&handler, "m3", TEST_NAMES).await;

    let all = delivered(&handler, &project, UNBOUNDED);
    assert_eq!(
        contents(&all),
        sorted([stated(TEST_NAMES), stated(DB_SCHEMA), stated(RETRY_LOOP)])
    );
    let two_of_three = two_of_three(&all);
    let unmarked_block = memory_render::render_delivered_memory_block(&all);
    let element_charge = m0_compose::section_cost(
        &memory_render::also_in_memory_rows(true, true),
        memory_render::ALSO_IN_MEMORY_SECTION,
        crate::token_cache::cached_estimate_tokens,
    );
    for quote in [DB_SCHEMA, RETRY_LOOP] {
        let line = format!("{}: {}\n", id_of(&all, quote), stated(quote));
        assert!(
            crate::token_cache::cached_estimate_tokens(&line) as u64 > element_charge,
            "the row left out makes room for the element: {quote}"
        );
    }

    assert_eq!(
        facts_and_element(&delivered(&handler, &project, two_of_three)),
        (
            sorted([stated(TEST_NAMES), stated(RETRY_LOOP)]).to_vec(),
            vec![MORE_STATEMENTS.to_owned()]
        ),
        "with no mark the budget admits the two newest rows"
    );

    let store = handler.kernel.kernel_store().unwrap();
    let marks = [
        (id_of(&all, RETRY_LOOP), Mark::Episode),
        (id_of(&all, DB_SCHEMA), Mark::Standing),
    ];
    let deadline = Instant::now() + Duration::from_secs(5);
    block_order::record(&store, &scope(&project), &marks, MODEL, deadline).unwrap();

    assert_eq!(
        facts_and_element(&delivered(&handler, &project, two_of_three)),
        (
            sorted([stated(TEST_NAMES), stated(DB_SCHEMA)]).to_vec(),
            vec![MORE_STATEMENTS.to_owned()]
        ),
        "the oldest row is delivered and the newer episode row is left out"
    );
    let marked = delivered(&handler, &project, UNBOUNDED);
    assert_eq!(contents(&marked), contents(&all));
    assert_eq!(
        memory_render::render_delivered_memory_block(&marked),
        unmarked_block,
        "the same rows render the same block"
    );
}

fn mark_records(handler: &Handler, project: &Path) -> Vec<(String, String, Value)> {
    let store = handler.kernel.kernel_store().unwrap();
    let read = kernel_routes::read::read_visible(
        &store,
        &scope(project),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("block-order"),
    )
    .unwrap();
    let mut records: Vec<(String, String, Value)> = read
        .rows
        .iter()
        .map(|row| {
            let decision = &read.decisions[&row.object.object_id];
            assert_eq!(row.object.source_kind, "block_order_judge");
            assert_eq!(row.object.source_id, "block_order");
            assert_eq!(decision.decision_kind, "standing_mark");
            assert!(decision.decision_id.starts_with("bod_"), "{decision:?}");
            (
                decision.object_id.clone(),
                decision.payload.summary.clone(),
                serde_json::from_str(&decision.payload.rationale).unwrap(),
            )
        })
        .collect();
    records.sort_by(|left, right| left.0.cmp(&right.0));
    records
}

#[tokio::test]
async fn a_drained_queue_answers_ready_and_its_run_records_the_replys_marks() {
    let (handler, producer, _dir, project) = project().await;
    state(&handler, "m1", DB_SCHEMA).await;
    state(&handler, "m2", RETRY_LOOP).await;
    let open = "I am halfway through moving the upload handler to streaming.";
    capture(
        &handler,
        WRITER,
        "writer",
        &[("m3", "user", open)],
        |_, _| vec![classed(open, "current_work")],
    )
    .await;
    state(&handler, "m4", TEST_NAMES).await;
    let rows = delivered(&handler, &project, UNBOUNDED);
    assert_eq!(rows.len(), 4, "{rows:?}");
    let lasting: Vec<CanonicalMemory> = rows
        .iter()
        .filter(|row| row.category != memory_render::CURRENT_WORK_SECTION)
        .cloned()
        .collect();
    let two_of_three = two_of_three(&lasting);
    assert_eq!(connects(&producer), 0, "capture runs no daemon model");

    script(&producer, "1 standing\n2. episode\n3: standing\n");
    drained_next(&handler).await;
    settle(&handler).await;

    let calls = attempts(&producer);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].system, block_order::SYSTEM_PROMPT);
    assert_eq!(
        calls[0].prompt,
        numbered(&[stated(TEST_NAMES), stated(RETRY_LOOP), stated(DB_SCHEMA)])
    );
    assert_eq!(calls[0].model, CHAIN_MODEL);
    assert!(
        calls[0].session_id.starts_with("eidnara-block_order:"),
        "{calls:?}"
    );
    assert_eq!(*producer.harnesses.lock().unwrap(), ["pi"]);
    assert_eq!(
        *producer.purges.lock().unwrap(),
        [calls[0].session_id.clone()],
        "the execution session is purged after the call"
    );
    let waits = producer.await_timeouts.lock().unwrap().clone();
    assert_eq!(waits.len(), 1);
    assert!(
        waits[0] <= Duration::from_secs(90) && waits[0] > Duration::from_secs(80),
        "{waits:?}"
    );

    let expected: HashMap<String, Mark> = [
        (id_of(&rows, TEST_NAMES), Mark::Standing),
        (id_of(&rows, RETRY_LOOP), Mark::Episode),
        (id_of(&rows, DB_SCHEMA), Mark::Standing),
    ]
    .into();
    assert_eq!(stored_marks(&handler, &project), expected);
    let records = mark_records(&handler, &project);
    assert_eq!(records.len(), 3, "{records:?}");
    for (object, memory, rationale) in &records {
        assert_eq!(*object, block_order::mark_id(&scope(&project), memory));
        assert_eq!(
            *rationale,
            json!({"source": "block_order", "mark": expected[memory].word(), "model": CHAIN_MODEL})
        );
    }
    assert_eq!(
        contents(&delivered(&handler, &project, UNBOUNDED)),
        contents(&rows),
        "judging changes no memory"
    );
    let trimmed = delivered(&handler, &project, two_of_three);
    assert_eq!(
        facts_and_element(&trimmed),
        (
            sorted([stated(TEST_NAMES), stated(DB_SCHEMA)]).to_vec(),
            vec![MORE_STATEMENTS.to_owned(), MORE_WORK.to_owned()]
        ),
        "the block read orders by the recorded marks"
    );
    assert_eq!(
        trimmed.len(),
        4,
        "the budget leaves out the episode row and the work in progress: {trimmed:?}"
    );

    drained_next(&handler).await;
    settle(&handler).await;
    assert_eq!(connects(&producer), 1, "every lasting row holds a mark");

    let store = handler.kernel.kernel_store().unwrap();
    let again = [(id_of(&rows, RETRY_LOOP), Mark::Standing)];
    let deadline = Instant::now() + Duration::from_secs(5);
    block_order::record(&store, &scope(&project), &again, MODEL, deadline).unwrap();
    assert_eq!(stored_marks(&handler, &project), expected);
    assert_eq!(mark_records(&handler, &project), records);
}

#[tokio::test]
async fn a_run_continues_with_the_next_batch_while_its_calls_record_marks() {
    let (handler, producer, _dir, project) = project().await;
    seed(&handler, &project, 0..45);
    let all_standing: String = (1..=40).map(|n| format!("{n} standing\n")).collect();
    script(&producer, &all_standing);
    script(
        &producer,
        "1 episode\n2 episode\n3 episode\n4 episode\n5 episode\n",
    );
    drained_next(&handler).await;
    settle(&handler).await;

    let calls = attempts(&producer);
    assert_eq!(calls.len(), 2, "two batches cover the 45 rows");
    let first: Vec<String> = (0..40).map(convention).collect();
    let second: Vec<String> = (40..45).map(convention).collect();
    assert_eq!(calls[0].prompt, numbered(&first));
    assert_eq!(calls[1].prompt, numbered(&second));
    assert_ne!(calls[0].session_id, calls[1].session_id);
    assert_eq!(producer.purges.lock().unwrap().len(), 2);
    let marks = stored_marks(&handler, &project);
    assert_eq!(marks.len(), 45);
    assert_eq!(marks[&convention_id(0)], Mark::Standing);
    assert_eq!(marks[&convention_id(44)], Mark::Episode);
}

#[tokio::test]
async fn a_run_ends_after_four_batches_or_at_a_call_that_records_no_mark() {
    let (handler, producer, _dir, project) = project().await;
    seed(&handler, &project, 0..170);
    for _ in 0..5 {
        script(&producer, "1 standing\n");
    }
    drained_next(&handler).await;
    settle(&handler).await;
    assert_eq!(
        attempts(&producer).len(),
        4,
        "a run makes four calls at most"
    );
    assert_eq!(producer.await_results.lock().unwrap().len(), 1);
    let marks = stored_marks(&handler, &project);
    let mut marked: Vec<String> = marks.into_keys().collect();
    marked.sort_unstable();
    assert_eq!(
        marked,
        [0, 40, 80, 120].map(convention_id),
        "each call marked the first row of its batch"
    );

    producer.await_results.lock().unwrap().clear();
    script(&producer, "None of these can be judged.");
    script(&producer, "1 standing\n");
    drained_next(&handler).await;
    settle(&handler).await;
    let calls = attempts(&producer);
    assert_eq!(calls.len(), 5, "a call that records no mark ends its run");
    let rest: Vec<String> = (160..170).map(convention).collect();
    assert_eq!(calls[4].prompt, numbered(&rest));
    assert_eq!(stored_marks(&handler, &project).len(), 4);
}

#[tokio::test]
async fn a_failed_capped_or_timed_out_call_records_nothing() {
    use HistorySummarizerProducerError as Failure;
    let capped = || ProducerOutput {
        text: "1 standing\n".to_owned(),
        length_capped: true,
        model: None,
    };
    for case in ["connect", "start", "run", "timeout", "capped"] {
        let (handler, producer, _dir, project) = project().await;
        seed(&handler, &project, 0..1);
        let failed = || Failure::Protocol("scripted failure".to_owned());
        match case {
            "connect" => producer.connect_errors.lock().unwrap().push_back(failed()),
            "start" => producer
                .start_errors
                .lock()
                .unwrap()
                .push_back(Err(failed())),
            "run" => producer
                .await_results
                .lock()
                .unwrap()
                .push_back(Err(failed())),
            "timeout" => producer
                .await_results
                .lock()
                .unwrap()
                .push_back(Err(Failure::TimedOut)),
            _ => producer
                .await_results
                .lock()
                .unwrap()
                .push_back(Ok(capped())),
        }
        drained_next(&handler).await;
        settle(&handler).await;
        assert_eq!(connects(&producer), 1, "{case}");
        assert!(stored_marks(&handler, &project).is_empty(), "{case}");
        assert!(mark_records(&handler, &project).is_empty(), "{case}");
        let purged = producer.purges.lock().unwrap().len();
        assert_eq!(purged, usize::from(case != "connect"), "{case}");

        script(&producer, "1 standing\n");
        drained_next(&handler).await;
        settle(&handler).await;
        assert_eq!(
            connects(&producer),
            1,
            "{case}: the row was asked about in this process"
        );
        assert!(stored_marks(&handler, &project).is_empty(), "{case}");
    }
}

#[tokio::test]
async fn a_row_is_asked_about_once_in_a_process() {
    let (handler, producer, _dir, project) = project().await;
    seed(&handler, &project, 0..2);
    script(&producer, "1 episode\n2 perhaps standing\n7 standing\n");
    drained_next(&handler).await;
    settle(&handler).await;
    assert_eq!(attempts(&producer).len(), 1);
    let marked: HashMap<String, Mark> = [(convention_id(0), Mark::Episode)].into();
    assert_eq!(stored_marks(&handler, &project), marked);

    drained_next(&handler).await;
    settle(&handler).await;
    assert_eq!(connects(&producer), 1, "the unmarked row was asked about");

    seed(&handler, &project, 2..3);
    script(&producer, "1 standing\n");
    drained_next(&handler).await;
    settle(&handler).await;
    let calls = attempts(&producer);
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].prompt, numbered(&[convention(2)]));
    assert_eq!(stored_marks(&handler, &project).len(), 2);
}

#[tokio::test]
async fn a_project_has_one_run_at_a_time() {
    let (handler, producer, _dir, project) = project().await;
    seed(&handler, &project, 0..1);
    producer.block_output.store(true, Ordering::SeqCst);
    let (reached, awaited) = tokio::sync::oneshot::channel::<()>();
    *producer.on_await_output.lock().unwrap() = Some(Box::new(move || {
        let _ = reached.send(());
    }));
    script(&producer, "1 standing\n");
    drained_next(&handler).await;
    tokio::time::timeout(Duration::from_secs(20), awaited)
        .await
        .unwrap()
        .unwrap();

    seed(&handler, &project, 1..2);
    drained_next(&handler).await;
    drained_next(&handler).await;
    assert_eq!(
        connects(&producer),
        1,
        "the project's run is still under way"
    );

    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    settle(&handler).await;
    let calls = attempts(&producer);
    assert_eq!(
        calls.len(),
        2,
        "the run goes on to the row stored meanwhile"
    );
    assert_eq!(calls[1].prompt, numbered(&[convention(1)]));
    assert_eq!(connects(&producer), 2);
    assert_eq!(stored_marks(&handler, &project).len(), 1);
}

#[tokio::test]
async fn a_cancelled_daemon_ends_the_run_and_purges_its_session() {
    let (handler, producer, _dir, project) = project().await;
    seed(&handler, &project, 0..1);
    producer.block_output.store(true, Ordering::SeqCst);
    let (reached, awaited) = tokio::sync::oneshot::channel::<()>();
    *producer.on_await_output.lock().unwrap() = Some(Box::new(move || {
        let _ = reached.send(());
    }));
    script(&producer, "1 standing\n");
    drained_next(&handler).await;
    tokio::time::timeout(Duration::from_secs(20), awaited)
        .await
        .unwrap()
        .unwrap();

    handler.cancel.cancel();
    handler.tasks.close();
    tokio::time::timeout(Duration::from_secs(20), handler.tasks.wait())
        .await
        .unwrap();
    assert_eq!(producer.purges.lock().unwrap().len(), 1);
    assert!(stored_marks(&handler, &project).is_empty());
}

#[tokio::test]
async fn a_reply_the_capture_gate_does_not_admit_records_nothing() {
    for held in [true, false] {
        let (handler, producer, _dir, project) = project().await;
        handler.native_capture.lock().unwrap().set_waits_for_test(
            crate::memory_capture::CaptureWaits {
                plan_commit_budget: Duration::from_secs(10),
                commit_wait: Duration::from_millis(if held { 100 } else { 5_000 }),
            },
        );
        seed(&handler, &project, 0..1);
        script(&producer, "1 standing\n");
        let gate = Arc::clone(&handler.capture_commit_gate);
        let (release, released) = std::sync::mpsc::channel::<()>();
        let (entered, taken) = std::sync::mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            let gate = held.then(|| gate.lock().unwrap());
            entered.send(()).unwrap();
            let _ = released.recv();
            drop(gate);
        });
        taken.recv().unwrap();
        drained_next(&handler).await;
        settle(&handler).await;
        drop(release);
        holder.join().unwrap();
        assert_eq!(attempts(&producer).len(), 1);
        assert_eq!(stored_marks(&handler, &project).len(), usize::from(!held));
    }
}

#[tokio::test]
async fn capture_disabled_or_a_queue_with_work_starts_no_run() {
    let (handler, producer, _dir, project) = project().await;
    seed(&handler, &project, 0..1);
    bind(
        &handler,
        SWITCHED_OFF,
        &project,
        "off",
        default_test_config(),
    );
    let refused = next(&handler, SWITCHED_OFF, "off").await;
    assert_eq!(refused, json!({"state": "disabled"}));
    settle(&handler).await;
    assert_eq!(connects(&producer), 0, "capture is off for the route");

    let queued = json!({
        "method": "memory.capture", "session_id": "writer", "model": "test/model",
        "messages": [{"id": "m2", "role": "user", "text": "Thanks, that looks right."}],
    });
    let accepted = body(
        handler
            .handle_memory_capture(test_route(WRITER), &queued)
            .await,
    );
    assert_eq!(accepted["state"], "accepted", "{accepted}");
    let work = next(&handler, WRITER, "writer").await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(work["system"], crate::memory_capture::CAPTURE_SYSTEM_PROMPT);
    assert_eq!(work["max_output_tokens"], 8192);
    settle(&handler).await;
    assert_eq!(connects(&producer), 0, "a source awaits extraction");

    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| json!({"message_id": message["id"], "memories": []}))
        .collect();
    let submission = json!({
        "method": "memory.capture.submit", "session_id": "writer", "lease": work["lease"],
        "model": work["model"],
        "output": json!({"version": 1, "decisions": decisions}).to_string(),
    });
    let receipt = body(
        handler
            .handle_native_capture_submit(test_route(WRITER), &submission)
            .await,
    );
    assert_eq!(receipt["state"], "processed", "{receipt}");
    settle(&handler).await;
    assert_eq!(connects(&producer), 0, "a submit starts no run");

    script(&producer, "1 standing\n");
    drained_next(&handler).await;
    settle(&handler).await;
    assert_eq!(connects(&producer), 1, "the drained queue starts the run");
    assert_eq!(stored_marks(&handler, &project).len(), 1);
}

#[tokio::test]
async fn a_run_names_the_chain_model_or_else_the_model_of_the_request() {
    let (handler, producer, _dir, project) = project().await;
    seed(&handler, &project, 0..1);
    let no_chain = DaemonConfig {
        model_chain: Vec::new(),
        ..capture_config()
    };
    bind(&handler, NO_CHAIN, &project, "bare", no_chain);
    let request = json!({"method": "memory.capture.next", "session_id": "bare"});
    let reply = body(
        handler
            .handle_native_capture_next(test_route(NO_CHAIN), &request)
            .await,
    );
    assert_eq!(reply["state"], "ready", "{reply}");
    settle(&handler).await;
    assert_eq!(connects(&producer), 0, "no model is known");

    script(&producer, "1 standing\n");
    let reply = next(&handler, NO_CHAIN, "bare").await;
    assert_eq!(reply["state"], "ready", "{reply}");
    settle(&handler).await;
    let calls = attempts(&producer);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].model, MODEL, "the request's model");

    seed(&handler, &project, 1..2);
    script(&producer, "1 episode\n");
    drained_next(&handler).await;
    settle(&handler).await;
    let calls = attempts(&producer);
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].model, CHAIN_MODEL, "the chain's first entry");
    let models: Vec<Value> = mark_records(&handler, &project)
        .into_iter()
        .map(|(_, _, rationale)| rationale["model"].clone())
        .collect();
    assert_eq!(models.len(), 2);
    assert!(models.contains(&json!(MODEL)) && models.contains(&json!(CHAIN_MODEL)));
}

#[tokio::test]
async fn a_kernel_caller_changes_no_block_order_mark() {
    let (handler, _state, _dir, project) = project().await;
    state(&handler, "m1", DB_SCHEMA).await;
    let rows = delivered(&handler, &project, UNBOUNDED);
    let store = handler.kernel.kernel_store().unwrap();
    let marks = [(id_of(&rows, DB_SCHEMA), Mark::Episode)];
    let deadline = Instant::now() + Duration::from_secs(5);
    block_order::record(&store, &scope(&project), &marks, MODEL, deadline).unwrap();
    let before = mark_records(&handler, &project);
    let mark = before[0].0.clone();

    let spec = |object_id: &str, decision_id: &str, domain: &str| {
        json!({
            "decision_id": decision_id,
            "object_id": object_id,
            "domain_id": domain,
            "decision_kind": "standing_mark",
            "payload": {
                "summary": marks[0].0,
                "rationale": r#"{"source":"block_order","mark":"standing","model":"a/b"}"#,
            },
            "source_id": "block_order",
            "source_revision": 1,
        })
    };
    for (key, operation) in [
        (
            "insert-into-domain",
            json!({"op": "insert_decision", "spec": spec("forged", "dec-forged", "block-order")}),
        ),
        (
            "insert-object-prefix",
            json!({"op": "insert_decision", "spec": spec("bom_forged", "dec-forged", "memory")}),
        ),
        (
            "insert-decision-prefix",
            json!({"op": "insert_decision", "spec": spec("forged", "bod_forged", "memory")}),
        ),
        (
            "insert-domain-object",
            json!({"op": "insert_decision",
                   "spec": spec("domain:block-order", "dec-forged", "memory")}),
        ),
        (
            "replace-mark",
            json!({"op": "supersede_decision", "replaced_object_id": mark,
                   "spec": spec("mem-next", "dec-next", "memory")}),
        ),
        (
            "retire-mark",
            json!({"op": "retire_decision", "object_id": mark}),
        ),
        (
            "mark-stale",
            json!({"op": "disposition", "object_id": mark, "event": "mark_stale"}),
        ),
    ] {
        let request = kernel_route_fixtures::commit_request(
            &project,
            "writer",
            key,
            vec![operation],
            Vec::new(),
        );
        let refused = tool_body(
            handler
                .dispatch_value_for_test(test_route(WRITER), request)
                .await,
        );
        assert_eq!(refused["state"]["kind"], "invalid", "{key}: {refused}");
        assert_eq!(
            refused["state"]["reason"], "invalid_input",
            "{key}: {refused}"
        );
    }
    for (upload, field, value) in [
        ("ingest-object-prefix", "object_id", "bom_forged"),
        ("ingest-domain-object", "object_id", "domain:block-order"),
        ("ingest-domain", "domain_id", "block-order"),
        ("ingest-source-kind", "source_kind", "block_order_judge"),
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
    assert_eq!(mark_records(&handler, &project), before);
    assert_eq!(stored_marks(&handler, &project), marks.into());

    let read = kernel_routes::read::read_visible(
        &store,
        &scope(&project),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("block-order"),
    )
    .unwrap();
    let subject = crate::claim_sources::ClaimSubject::from_object(&read.rows[0].object).unwrap();
    let claims = crate::claim_sources::claim_units(&subject, &read.decisions[&mark]).unwrap();
    assert!(claims.units.is_empty(), "search publishes no mark");
}
