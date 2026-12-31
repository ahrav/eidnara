//! Outside seat h421 (explore, system). A measurement, and no test of the product: under which connected host's name
//! the daemon makes each of its own model runs where Pi and OpenCode are open on one project. Every sentence of the
//! desk was typed in a session of Pi. A run of the daemon's own is made by the daemon's backend for one harness and
//! under the claims of one route; a row names the harness that the run's producer was connected for and the session
//! that the run names. No connected host is handed such a run, so none of them can end it or bound its time.
//!
//! Run: `cargo test -p daemon --lib --locked whose_work -- --nocapture --test-threads=1`

use super::*;

/// The route of the OpenCode session, which is opened last.
const OPENCODE: u16 = 34;

/// Each run that a producer was asked for since the last call: who asks, the session that the run names, the model.
fn runs(desk: &Desk) -> Vec<(Caller, String, String)> {
    let state = &desk.rig.state;
    state.await_results.lock().unwrap().clear();
    let attempts = std::mem::take(&mut *state.attempts.lock().unwrap());
    let run = |sent: ProducerAttempt| {
        let caller = Caller::of(&sent.system, &sent.model);
        (caller, sent.session_id, sent.model)
    };
    attempts.into_iter().map(run).collect()
}

/// The harness of each connection that a producer was opened for since the last call.
fn connects(desk: &Desk) -> Vec<String> {
    std::mem::take(&mut *desk.rig.state.harnesses.lock().unwrap())
}

fn report(what: &str, desk: &Desk) {
    println!("h421 case: {what}");
    println!("h421   producers were connected for: {:?}", connects(desk));
    for (caller, session, model) in runs(desk) {
        println!("h421   run | {caller:?} | names the session {session} | model {model}");
    }
}

/// One routed request on `channel`.
async fn call_on(desk: &Desk, channel: u16, request: Value) -> Value {
    memory_auto_delivery_tests::body(
        desk.rig
            .handler
            .dispatch_value_for_test(test_route(channel), request)
            .await,
    )
}

/// Answers a piece of capture's work on `channel` as a model that finds nothing to keep.
async fn answer_capture(desk: &Desk, channel: u16, session: &str, work: &Value) -> Value {
    let [system, model, prompt] =
        ["system", "model", "prompt"].map(|key| work[key].as_str().unwrap());
    let output = match Caller::of(system, model) {
        Caller::Reading => json!({"statements": []}),
        Caller::Changes => json!({"changes": []}),
        _ => {
            let prompt: Value = serde_json::from_str(prompt).unwrap();
            let messages = prompt["messages"].as_array().unwrap().iter();
            let decisions: Vec<Value> = messages
                .map(|message| json!({"message_id": message["id"], "memories": []}))
                .collect();
            json!({"version": 1, "decisions": decisions})
        }
    };
    let submitted = json!({
        "method": "memory.capture.submit", "session_id": session,
        "lease": work["lease"], "model": work["model"], "output": output.to_string(),
    });
    call_on(desk, channel, submitted).await
}

/// Opens the OpenCode session behind the sessions of Pi, so that its route is the newest of the project.
async fn opencode_joins(desk: &Desk) {
    let identity = kernel_route_fixtures::route_identity(&desk.rig.project, "opencode", "o1");
    let bound = desk.rig.handler.bind(test_route(OPENCODE), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    connects(desk);
    runs(desk);
}

/// The reviews of a memory, the sorting and the summary, with an OpenCode session opened behind four of Pi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn whose_work_the_daemons_own_runs_with_pi_beside_opencode() {
    let desk = Desk::open(File::Own("{}"), true).await;
    let rig = &desk.rig;
    opencode_joins(&desk).await;

    rig.flagged(&[RETAIN]);
    rig.drain().await;
    report(
        "the first look and the review of a memory that pi/s1 typed, with later evidence of pi/s2; opencode/o1 joined last",
        &desk,
    );

    // The sorting is asked for where the memories do not fit a session's block, and these are few.
    {
        let mut bindings = rig.handler.bindings.lock().unwrap();
        for route in bindings.by_route.values_mut() {
            route.binding.config.memory_budget_tokens = 1.0;
        }
    }
    desk.say("late", "Write the changelog in the past tense.")
        .await;
    // Pi takes and answers each piece of its queue, and OpenCode asks behind each answer: its own queue is empty.
    let next = |session: &str| json!({"method": "memory.capture.next", "session_id": session, "model": "custom-native/model"});
    let mut handed = Vec::new();
    for _ in 0..16 {
        let work = call_on(&desk, FIRST, next("s1")).await;
        if work["state"] != "work" {
            break;
        }
        let [system, model] = ["system", "model"].map(|key| work[key].as_str().unwrap());
        handed.push(format!("{:?}", Caller::of(system, model)));
        let settled = answer_capture(&desk, FIRST, "s1", &work).await;
        let asked = call_on(&desk, OPENCODE, next("o1")).await;
        println!(
            "h421   pi/s1 answered a piece ({}); opencode/o1 then asks and is told {}",
            settled["state"], asked["state"]
        );
    }
    rig.settle_capture().await;
    println!("h421   pieces handed to pi/s1: {handed:?}");
    report(
        "the sorting behind the last piece: opencode/o1's ask was the first to find the project's queues drained",
        &desk,
    );

    rig.answers_from(None, &["This is no summary."]);
    call_transform_request_on_channel(&rig.handler, LONG, request(big_messages())).await;
    rig.settle_capture().await;
    report("the summary of the long session pi/ses", &desk);
}

/// The typed classifier's lease and the review of a session, with an OpenCode session opened behind four of Pi. The
/// memory under review was typed in pi/s1; the session pi/s2 asks for the classifier's work, and pi/s1 answers it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn whose_work_the_classifiers_lease_and_the_review_of_a_session() {
    let desk = Desk::open(File::Own("{}"), false).await;
    let rig = &desk.rig;
    opencode_joins(&desk).await;

    let next = json!({"method": NEXT, "session_id": "s2", "classifier": CLASSIFIER});
    call_on(&desk, SECOND, next.clone()).await;
    let worker = Arc::clone(&rig.worker);
    let drain = tokio::spawn(async move { worker.drain(&CancellationToken::new()).await });
    println!(
        "h421 case: the classifier's work for a memory that pi/s1 typed; pi/s2 asks, pi/s1 answers"
    );
    while !drain.is_finished() {
        let work = call_on(&desk, SECOND, next.clone()).await;
        if work["state"] == "work" {
            println!(
                "h421   pi/s2 is handed a lease of the classifier {} with {} ms",
                work["classifier"], work["max_duration_ms"]
            );
            // The answer goes in on the route of pi/s1, which took no lease.
            rig.answer_classifier(&work, 0.0).await;
            println!("h421   pi/s1's answer under pi/s2's lease was processed");
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    drain.await.unwrap();
    report("the runs of the daemon's own beside the classifier", &desk);

    desk.say_no("session");
    rig.answers(&[NO_CHANGES; 8]);
    rig.drain().await;
    report("the review of the sessions that ended", &desk);
}
