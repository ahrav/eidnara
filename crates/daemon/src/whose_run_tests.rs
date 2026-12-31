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

/// Prints the runs since the last call, and returns the harness of each connection that was opened for them.
fn report(what: &str, desk: &Desk) -> Vec<String> {
    let connected = connects(desk);
    println!("h421 case: {what}");
    println!("h421   producers were connected for: {connected:?}");
    for (caller, session, model) in runs(desk) {
        println!("h421   run | {caller:?} | names the session {session} | model {model}");
    }
    connected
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

/// The reviews of a memory, the sorting and the summary on a desk whose sentences were all typed in sessions of Pi,
/// with an OpenCode session open beside them. `opencode_is_last` says whether OpenCode's route is the newest of the
/// project and whether OpenCode asks capture for work behind each of Pi's answers; without it the sessions of Pi are
/// bound anew behind OpenCode, and Pi alone asks. Returns the harness under which the reviews and the sorting ran.
async fn own_runs(opencode_is_last: bool) -> (Vec<String>, Vec<String>) {
    let desk = Desk::open(File::Own("{}"), true).await;
    let rig = &desk.rig;
    opencode_joins(&desk).await;
    let order = if opencode_is_last {
        "opencode/o1 was bound last and asks behind each answer of pi/s1"
    } else {
        desk.start_sessions().await;
        "the sessions of Pi were bound anew behind opencode/o1, and pi/s1 alone asks"
    };

    rig.flagged(&[RETAIN]);
    rig.drain().await;
    let reviewed = report(
        &format!(
            "the first look and the review of a memory that pi/s1 typed, with later evidence of pi/s2; {order}"
        ),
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
    // Pi takes and answers each piece of its queue. OpenCode's own queue is empty.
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
        assert_eq!(settled["state"], "processed", "{settled}");
        if opencode_is_last {
            let asked = call_on(&desk, OPENCODE, next("o1")).await;
            println!(
                "h421   pi/s1 answered a piece; opencode/o1 then asks and is told {}",
                asked["state"]
            );
        }
    }
    rig.settle_capture().await;
    println!("h421   pieces handed to pi/s1: {handed:?}");
    let sorted = report(
        &format!("the sorting behind the last piece of pi/s1's queue; {order}"),
        &desk,
    );

    rig.answers_from(None, &["This is no summary."]);
    call_transform_request_on_channel(&rig.handler, LONG, request(big_messages())).await;
    rig.settle_capture().await;
    let summarized = report("the summary of the long session pi/ses", &desk);
    assert_eq!(
        summarized,
        ["pi"],
        "a summary runs under its session's harness"
    );
    (reviewed, sorted)
}

/// Every sentence was typed in Pi. Where OpenCode's route is the newest and OpenCode's ask is the first to find the
/// queues drained, the reviews and the sorting run under OpenCode; where Pi's are, under Pi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn whose_work_the_daemons_own_runs_with_pi_beside_opencode() {
    let (reviewed, sorted) = own_runs(true).await;
    assert_eq!(
        (reviewed.as_slice(), sorted.as_slice()),
        (
            &["opencode".to_owned(), "opencode".to_owned()][..],
            &["opencode".to_owned()][..]
        )
    );
    let (reviewed, sorted) = own_runs(false).await;
    assert_eq!(
        (reviewed.as_slice(), sorted.as_slice()),
        (
            &["pi".to_owned(), "pi".to_owned()][..],
            &["pi".to_owned()][..]
        )
    );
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

/// A review of a memory that pi/s1 typed, where OpenCode's route is the newest of the project and the host has no
/// runner for OpenCode. This desk stands in for that host: while OpenCode's route is the newest it refuses every start
/// of a pass with `harness_unavailable`. Then the sessions of Pi are bound anew, and no start is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn whose_work_a_review_behind_a_harness_without_a_runner() {
    use crate::history_summarizer_producer::host_terminal_for_test;
    let desk = Desk::open(File::Own("{}"), true).await;
    let rig = &desk.rig;
    opencode_joins(&desk).await;
    rig.flagged(&[RETAIN]);
    // The starts since the last look, by who asks, without a touch of the answers that wait.
    let starts = || {
        let attempts = std::mem::take(&mut *rig.state.attempts.lock().unwrap());
        let asks = |sent: ProducerAttempt| format!("{:?}", Caller::of(&sent.system, &sent.model));
        attempts.into_iter().map(asks).collect::<Vec<_>>()
    };
    println!(
        "h421 case: a review of a memory that pi/s1 typed; opencode/o1 is the newest route and its starts are refused with harness_unavailable"
    );
    for pass in 1..=3 {
        // The host has no runner for OpenCode, so it refuses every start of the pass: more refusals than a pass takes.
        for _ in 0..64 {
            let refusal = Err(host_terminal_for_test("harness_unavailable"));
            rig.state.start_errors.lock().unwrap().push_back(refusal);
        }
        let settled = rig.drain().await;
        let unused = rig.state.start_errors.lock().unwrap().len();
        rig.state.start_errors.lock().unwrap().clear();
        println!(
            "h421   pass {pass}: {settled} settled | producers were connected for: {:?} | starts: {:?} | of 64 refusals {unused} left unused",
            connects(&desk),
            starts()
        );
    }
    let listed = |page: Value| page.to_string().chars().take(1200).collect::<String>();
    println!(
        "h421   review.list behind the three passes: {}",
        listed(rig.review_list().await)
    );
    desk.start_sessions().await;
    let settled = rig.drain().await;
    println!(
        "h421   the sessions of Pi are bound anew, no start is refused: {settled} settled | producers were connected for: {:?} | starts: {:?}",
        connects(&desk),
        starts()
    );
    println!(
        "h421   review.list at the end: {}",
        listed(rig.review_list().await)
    );
}

/// The same review, followed for a minute, under the default branch's rule and with the seat's third prototype on for
/// the desk's worker: a start that the host refused ahead of a run ends the run, and the job keeps what is left of its
/// attempts. Pass 1 runs under OpenCode's route, whose starts are refused. Then the sessions of Pi are bound anew; a
/// pass at once, and a pass behind the 60 s for which a project's reviews wait out a failed first look, by the
/// machine's clock. Returns the lines of the desk.
async fn a_review_behind_a_refused_start(keeps_attempts: bool) -> Vec<String> {
    use crate::history_summarizer_producer::host_terminal_for_test;
    let desk = Desk::open(File::Own("{}"), true).await;
    let rig = &desk.rig;
    opencode_joins(&desk).await;
    let rule = if keeps_attempts {
        rig.worker.switched.end_run_behind_a_refusal_for_test();
        "KeepsAttempts"
    } else {
        "Tip"
    };
    rig.flagged(&[RETAIN]);
    let starts = || {
        let attempts = std::mem::take(&mut *rig.state.attempts.lock().unwrap());
        let asks = |sent: ProducerAttempt| format!("{:?}", Caller::of(&sent.system, &sent.model));
        attempts.into_iter().map(asks).collect::<Vec<_>>()
    };
    let listed = |page: Value| {
        page["items"]
            .to_string()
            .chars()
            .take(400)
            .collect::<String>()
    };
    let mut lines = Vec::new();
    for _ in 0..64 {
        let refusal = Err(host_terminal_for_test("harness_unavailable"));
        rig.state.start_errors.lock().unwrap().push_back(refusal);
    }
    let settled = rig.drain().await;
    rig.state.start_errors.lock().unwrap().clear();
    lines.push(format!(
        "h421 minute | {rule} | pass 1, opencode/o1 the newest and refused: {settled} settled | connected for {:?} | starts {:?} | review.list {}",
        connects(&desk),
        starts(),
        listed(rig.review_list().await)
    ));
    desk.start_sessions().await;
    let settled = rig.drain().await;
    lines.push(format!(
        "h421 minute | {rule} | Pi bound anew, nothing refused, a pass at once: {settled} settled | connected for {:?} | starts {:?}",
        connects(&desk),
        starts()
    ));
    tokio::time::sleep(Duration::from_secs(61)).await;
    let settled = rig.drain().await;
    lines.push(format!(
        "h421 minute | {rule} | a pass 61 s later: {settled} settled | connected for {:?} | starts {:?} | review.list {}",
        connects(&desk),
        starts(),
        listed(rig.review_list().await)
    ));
    lines
}

/// The review behind a refused start under both rules, two desks at once, for about 62 s.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "waits 61 s by the machine's clock"]
async fn whose_work_a_review_keeps_its_attempts_behind_a_refused_start() {
    let (tip, kept) = tokio::join!(
        a_review_behind_a_refused_start(false),
        a_review_behind_a_refused_start(true)
    );
    for line in tip.into_iter().chain(kept) {
        println!("{line}");
    }
}
