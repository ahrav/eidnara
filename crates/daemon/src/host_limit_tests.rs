//! A summary's run that a later pass takes up again, whose session's last route closes a second time, or whose cancel the
//! host did not confirm stands under the host's limit still: no second run begins beside it, and it ends where its first wait
//! would have.

use super::*;

/// The host's answer to a cancel that it has no room for.
fn refused() -> HistorySummarizerProducerError {
    HistorySummarizerProducerError::Protocol("no room".to_string())
}

/// A session whose first run ended both of its waits without an answer, and whose cancel the host refuses `refusals` times.
async fn left_unconfirmed(
    producer: &Arc<ProducerState>,
    refusals: usize,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir, _project) =
        handler_with_store(Arc::clone(producer), default_test_config());
    for _ in 0..2 {
        let timed_out = Err(HistorySummarizerProducerError::TimedOut);
        producer.await_results.lock().unwrap().push_back(timed_out);
    }
    for _ in 0..refusals {
        producer.cancel_errors.lock().unwrap().push_back(refused());
    }
    fires(&handler, &store, 45_000).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
    (handler, store, dir)
}

/// A pass behind the rest of the last try, of `tokens` of the 50,000 that the model takes, and the end of the try that it begins.
async fn fires(handler: &Handler, store: &MemoryStore, tokens: u64) {
    join_transform_firing(handler).await;
    if store.has_cache_state("ses").unwrap() {
        expire_history_summarizer_backoff(store);
    }
    let pass = call_transform_request(handler, kept_request(big_messages(), tokens)).await;
    assert_eq!(pass["history_summarizer"]["fired"], true, "{pass}");
    join_transform_firing(handler).await;
}

/// The runs of `producer` that its host was asked to end, by their numbers.
fn asked_to_end(producer: &ProducerState) -> Vec<String> {
    let cancels = producer.cancels.lock().unwrap();
    let number = |run: &String| run.rsplit(':').next().unwrap_or_default().to_owned();
    cancels.iter().map(number).collect()
}

/// The wait for a run's answer ends, and the host refuses its cancel: the run can wait in the host's queue still. The next try begins no second run beside it. It asks for the end of the first again, rests where that is refused once more, and asks a model only behind the cancel that the host confirms. It rejects a try that goes by the time that has passed.
#[tokio::test(flavor = "current_thread")]
async fn no_second_run_begins_until_the_end_of_the_first_is_confirmed() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir) = left_unconfirmed(&producer, 2).await;
    fires(&handler, &store, 45_000).await;
    assert_eq!(
        producer.starts.load(Ordering::SeqCst),
        1,
        "the first run can be at work still"
    );
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1"]);
    let rest = store.load("ses").unwrap().meta.history_summarizer;
    assert!(
        rest.failure_backoff_at_ms
            .is_some_and(|until| until > now_ms())
    );

    // What the first run would have answered is no answer of the second, whose part is shorter.
    producer.outputs.lock().unwrap().clear();
    fires(&handler, &store, 45_000).await;
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1", "run-1"]);
    assert_eq!(producer.starts.load(Ordering::SeqCst), 2);
    assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
}

/// Eight tries on one part have failed and the cancel of the eighth is not confirmed. At 95 percent of the model's limit the note takes the place of the messages as before, since it asks no model. The run is still named behind it, so the try behind the note begins no second one until the host confirms the end of the first. It rejects a note that clears the hold, and a hold that keeps the note away.
#[tokio::test(flavor = "current_thread")]
async fn the_note_comes_beside_an_unconfirmed_run_and_frees_no_second_one() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir) = left_unconfirmed(&producer, 2).await;
    let loaded = store.load("ses").unwrap();
    let mut meta = loaded.meta;
    let counted = meta.history_summarizer.chunk_retry.as_mut().unwrap();
    counted.failures = history_summarizer_chunk::PLACEHOLDER_AFTER_FAILURES;
    store
        .commit("ses", loaded.row_version, &loaded.core, &meta)
        .unwrap();

    fires(&handler, &store, 48_000).await;
    let title = first_segment_title(&store).await;
    assert!(title.starts_with("Unsummarized messages 1-"), "{title}");
    assert_eq!(asked_to_end(&producer), ["run-1"], "the note asks nobody");

    fires(&handler, &store, 45_000).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1"]);
    fires(&handler, &store, 45_000).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 2);
}

/// Closes the route of `ses` and lets its two minutes pass.
async fn closes_for_two_minutes(handler: &Handler) {
    tokio::time::pause();
    handler.unbind_route(test_route(7));
    pass(Duration::from_millis(120_002)).await;
    tokio::time::resume();
    join_transform_firing(handler).await;
}

/// A session whose run began under `limits`, a `provider_timeouts_ms`, and was not ended at the first close of its last route, since the host refused the cancel. A pass under the limits `later` has taken it up again two minutes behind its start.
async fn taken_up_again(
    producer: &Arc<ProducerState>,
    limits: Option<Value>,
    later: Option<Value>,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    producer.block_output.store(true, Ordering::SeqCst);
    producer.cancel_errors.lock().unwrap().push_back(refused());
    let config = DaemonConfig {
        model_chain: vec!["anthropic/model".to_owned()],
        ..default_test_config()
    };
    let (handler, store, dir, _project) = handler_with_store(Arc::clone(producer), config);
    let under = |limits: Option<Value>| {
        let mut pass = request(big_messages());
        if let Some(limits) = limits {
            pass["provider_timeouts_ms"] = limits;
        }
        pass
    };
    let fired = call_transform_request(&handler, under(limits)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.await_outputs, 1).await;
    closes_for_two_minutes(&handler).await;
    assert_eq!(asked_to_end(producer), ["run-1"]);
    open_route(&handler, &dir, 7, ("daemon-test", "ses"));
    let found = call_transform_request(&handler, under(later)).await;
    let said = &found["history_summarizer"]["no_fire"];
    assert_eq!(said, "reattaching", "{found}");
    wait_for_count(&producer.await_outputs, 2).await;
    (handler, store, dir)
}

/// Moves the clock on by `seconds`.
async fn later(seconds: u64) {
    tokio::time::pause();
    pass(Duration::from_secs(seconds)).await;
    tokio::time::resume();
}

/// The bound of a session's closed routes ends a run whose cancel the host refuses, a pass takes the run up again, and the last route closes a second time. The run has two minutes from that close as from the first: it is cancelled there, and the next visit begins the summary anew with no rest. It rejects a bound that looks at the runs which a pass began alone.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_is_taken_up_again_has_two_minutes_behind_the_second_close_too() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir) = taken_up_again(&producer, None, None).await;
    tokio::time::pause();
    handler.unbind_route(test_route(7));
    pass(Duration::from_secs(119)).await;
    assert_eq!(asked_to_end(&producer), ["run-1"], "119 seconds back");
    pass(Duration::from_millis(1_002)).await;
    tokio::time::resume();
    wait_for_idle(&store).await;
    assert!(asked_to_end(&producer).len() > 1);
    let ended = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(ended.failure_backoff_at_ms, None);
    let why = ended.last_failure.unwrap_or_default();
    assert!(
        why.ends_with("the session has had no route for 120s"),
        "{why}"
    );

    open_route(&handler, &dir, 7, ("daemon-test", "ses"));
    producer.block_output.store(false, Ordering::SeqCst);
    let anew = call_transform(&handler, big_messages()).await;
    assert_eq!(anew["history_summarizer"]["fired"], true, "{anew}");
    join_transform_firing(&handler).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 2);
}

/// A model that works until it is cancelled, and behind that until `let_go`. It leaves a file behind.
struct Cancellable {
    let_go: CancellationToken,
}

impl host_runtime::model_execution::backend::LlmExecutionBackend for Cancellable {
    fn execute(
        &self,
        _: host_runtime::model_execution::backend::BackendRequest,
        _: host_runtime::model_execution::backend::EventSink,
        cancel: CancellationToken,
    ) -> host_runtime::model_execution::backend::BackendFuture {
        use host_runtime::model_execution::backend::{BackendError, BackendTerminal, ErrorClass};
        let let_go = self.let_go.clone();
        Box::pin(async move {
            cancel.cancelled().await;
            let_go.cancelled().await;
            BackendTerminal::Failed(BackendError {
                class: ErrorClass::Permanent,
                message: "stopped; additionally sensitive temp cleanup failed (PermissionDenied)"
                    .to_owned(),
                retry_after_secs: None,
                provider_code: None,
            })
        })
    }
}

/// A session whose run a real host has and nobody follows: its cancel was refused at the first close, and the pass of the next visit could not take it up again.
struct Unfollowed {
    handler: Handler,
    store: Arc<MemoryStore>,
    dir: tempfile::TempDir,
    host: Arc<host_runtime::model_execution::supervisor::Supervisor>,
    key: host_runtime::model_execution::supervisor::SessionKey,
    run: String,
    let_go: CancellationToken,
}

async fn unfollowed(producer: &Arc<ProducerState>) -> Unfollowed {
    use host_runtime::model_execution::{backend::Harness, protocol, supervisor};
    producer.block_output.store(true, Ordering::SeqCst);
    producer.cancel_errors.lock().unwrap().push_back(refused());
    let (handler, store, dir, project) =
        handler_with_store(Arc::clone(producer), default_test_config());
    let let_go = CancellationToken::new();
    let model = Cancellable {
        let_go: let_go.clone(),
    };
    let host = Arc::new(supervisor::Supervisor::new(Arc::new(model)));
    assert!(handler.usage_supervisor.set(Arc::clone(&host)).is_ok());
    let key = supervisor::SessionKey {
        project_root: project,
        harness: Harness::parse("opencode").unwrap(),
        session: "producer-session".to_owned(),
        principal: None,
    };
    let asks = protocol::SendRequest {
        prompt: "a prompt".to_owned(),
        system: None,
        provider: "anthropic".to_owned(),
        model: "model".to_owned(),
        max_output_tokens: 1,
    };
    let run = host.send(&key, asks, b"the bytes of the send").unwrap();
    let started = Ok(RunHandle {
        run_id: run.clone(),
    });
    producer.start_errors.lock().unwrap().push_back(started);
    call_transform(&handler, big_messages()).await;
    wait_for_count(&producer.await_outputs, 1).await;
    closes_for_two_minutes(&handler).await;
    open_route(&handler, &dir, 7, ("daemon-test", "ses"));
    not_taken_up(producer, &handler).await;
    Unfollowed {
        handler,
        store,
        dir,
        host,
        key,
        run,
        let_go,
    }
}

/// A pass that cannot take the session's run up again, since the host gives it no connection.
async fn not_taken_up(producer: &ProducerState, handler: &Handler) {
    producer.connect_errors.lock().unwrap().push_back(refused());
    let next = call_transform(handler, big_messages()).await;
    assert_eq!(next["history_summarizer"]["no_fire"], "reattaching");
    wait_for_reattach_to_finish(handler).await;
}

/// Nobody follows a run that the host has. It ends at the host two minutes behind the close of the session's last route all the same, and the next visit begins the summary anew with no rest. The file that the run left on the disk is no work that goes on, so the next visit asks for no end of it. A route that stands by then keeps the run.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_nobody_follows_ends_two_minutes_behind_the_last_route() {
    use host_runtime::model_execution::protocol;
    for comes_back in [false, true] {
        let producer = Arc::new(ProducerState::default());
        let Unfollowed {
            handler,
            store,
            dir,
            host,
            key,
            run,
            let_go,
        } = unfollowed(&producer).await;
        let_go.cancel();

        tokio::time::pause();
        handler.unbind_route(test_route(7));
        pass(Duration::from_secs(119)).await;
        assert_eq!(host.status(&key, &run).unwrap(), protocol::STATUS_RUNNING);
        if comes_back {
            open_route(&handler, &dir, 9, ("daemon-test", "ses"));
        }
        pass(Duration::from_millis(1_002)).await;
        tokio::time::resume();
        if comes_back {
            assert_eq!(host.status(&key, &run).unwrap(), protocol::STATUS_RUNNING);
            continue;
        }
        wait_for_idle(&store).await;
        assert_eq!(host.status(&key, &run).unwrap(), protocol::STATUS_CANCELLED);
        open_route(&handler, &dir, 7, ("daemon-test", "ses"));
        let anew = call_transform(&handler, big_messages()).await;
        assert_eq!(anew["history_summarizer"]["fired"], true, "{anew}");
        wait_for_count(&producer.starts, 2).await;
        assert_eq!(producer.cancels.lock().unwrap().len(), 1, "the refused one");
    }
}

/// The two minutes have passed and the host ends the run that nobody follows, which takes a while. The session is opened again meanwhile and begins its next run. That one is the new visit's: it stays in the row and among the host's runs. It rejects an end that forgets and frees by the session alone.
#[tokio::test(flavor = "current_thread")]
async fn the_end_of_a_closed_sessions_run_leaves_the_run_of_the_next_visit() {
    let producer = Arc::new(ProducerState::default());
    let left = unfollowed(&producer).await;
    let (handler, store) = (&left.handler, &left.store);
    closes_for_two_minutes(handler).await;
    let status = || left.host.status(&left.key, &left.run).unwrap();
    assert_eq!(status(), "cancelled", "and its work goes on");
    // The row is another writer's to free, as a pass does that finds the run missing.
    let missing = history_summarizer_producer::RunState::Missing { detail: None };
    producer.status_results.lock().unwrap().push_back(missing);
    open_route(handler, &left.dir, 7, ("daemon-test", "ses"));
    call_transform(handler, big_messages()).await;
    wait_for_reattach_to_finish(handler).await;
    expire_history_summarizer_backoff(store);
    let next = call_transform(handler, big_messages()).await;
    assert_eq!(next["history_summarizer"]["fired"], true, "{next}");
    wait_for_count(&producer.await_outputs, 2).await;
    let row = || store.load("ses").unwrap().meta.history_summarizer;
    let begun = row();
    assert_eq!(begun.state, HistorySummarizerPhase::AwaitingProducer);

    left.let_go.cancel();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(row(), begun);
    let held = handler.host_runs.of("ses").and_then(|run| run.run_id);
    assert_eq!(held, begun.producer_run_id);
}

/// The eleven minutes of a run pass while nobody follows it and a route of its session stands. The next pass ends it at the host, though it gets no connection to it.
#[tokio::test(flavor = "current_thread")]
async fn a_run_whose_time_has_passed_ends_with_the_next_pass_and_no_connection() {
    let producer = Arc::new(ProducerState::default());
    let left = unfollowed(&producer).await;
    left.let_go.cancel();
    let status = || left.host.status(&left.key, &left.run).unwrap();
    not_taken_up(&producer, &left.handler).await;
    assert_eq!(status(), "running", "it has time left");
    later(600).await;
    not_taken_up(&producer, &left.handler).await;
    assert_eq!(status(), "cancelled");
}

/// A run is taken up again under another path of its project, by which the host finds no run. That is no word of its end: it is asked for by the run's ID, and while that is refused no second run begins.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_the_host_does_not_find_by_its_session_is_ended_by_its_id() {
    let producer = Arc::new(ProducerState::default());
    for _ in 0..3 {
        producer.cancel_errors.lock().unwrap().push_back(refused());
    }
    let missing = history_summarizer_producer::RunState::Missing { detail: None };
    producer.status_results.lock().unwrap().push_back(missing);
    let (handler, store, dir) = held_firing(&producer).await;
    closes_for_two_minutes(&handler).await;
    open_route(&handler, &dir, 7, ("daemon-test", "ses"));
    call_transform(&handler, big_messages()).await;
    wait_for_reattach_to_finish(&handler).await;
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1"]);

    fires(&handler, &store, 45_000).await;
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1", "run-1"]);
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
}

/// The session is deleted while a try asks the host for the end of its earlier run, and the host refuses that end. The try writes its rest nowhere: the row stays gone.
#[tokio::test(flavor = "current_thread")]
async fn a_try_that_asks_for_an_end_over_a_delete_makes_no_row() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir) = left_unconfirmed(&producer, 2).await;
    expire_history_summarizer_backoff(&store);
    producer.block_cancel.store(true, Ordering::SeqCst);
    call_transform_request(&handler, kept_request(big_messages(), 45_000)).await;
    while producer.cancels.lock().unwrap().len() < 2 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    source_capture_tests::delete_session(&handler, "ses").await;
    assert!(!store.has_cache_state("ses").unwrap());
    producer.block_cancel.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    join_transform_firing(&handler).await;
    assert!(!store.has_cache_state("ses").unwrap());
}

/// A pass is under way as the last route of its session closes. It begins no run behind that: nobody is there for the call, and the next visit begins it.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_begins_no_run_behind_the_close_of_the_last_route() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let core = Arc::clone(&handler.core);
    let closes = move || core.unbind_route(test_route(7));
    let step = question_and_act_tests::AHEAD_OF_THE_PROOF;
    question_and_act_tests::leave_at(&handler, step, closes);
    let left = call_transform(&handler, big_messages()).await;
    assert_eq!(left["history_summarizer"]["fired"], false, "{left}");
    join_transform_firing(&handler).await;
    assert_eq!(producer.connects.load(Ordering::SeqCst), 0);

    open_route(&handler, &dir, 7, ("daemon-test", "ses"));
    let next = call_transform(&handler, big_messages()).await;
    assert_eq!(next["history_summarizer"]["fired"], true, "{next}");
}

/// A run that is taken up again has what is left of the daemon's eleven minutes since its start, and no eleven minutes anew. This one was taken up behind two, so it has nine more.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_is_taken_up_again_has_no_bound_anew() {
    let producer = Arc::new(ProducerState::default());
    let (_handler, store, _dir) = taken_up_again(&producer, None, None).await;
    later(520).await;
    assert_eq!(asked_to_end(&producer), ["run-1"], "ten minutes and 40 s");
    later(30).await;
    wait_for_idle(&store).await;
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1"]);
}

/// A run that began under the harness's limit for its model's provider ends at that limit, counted from its start, though the pass that takes it up again brings another limit or none. It counts as a run that this limit ended. It rejects a run that is waited for by the daemon's own bound, a limit whose time begins anew, and the limit of the later pass.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_is_taken_up_again_ends_at_the_limit_that_it_began_under() {
    for brings in [None, Some(json!({"anthropic": 500_000}))] {
        let producer = Arc::new(ProducerState::default());
        let began = Some(json!({"anthropic": 150_000}));
        let (_handler, store, _dir) = taken_up_again(&producer, began, brings).await;
        later(15).await;
        assert_eq!(asked_to_end(&producer), ["run-1"], "two minutes and 15 s");
        later(20).await;
        wait_for_idle(&store).await;
        assert_eq!(asked_to_end(&producer), ["run-1", "run-1"]);
        let row = store.load("ses").unwrap().meta.history_summarizer;
        let counted = row.chunk_retry.expect("the run is counted");
        assert_eq!((counted.failures, counted.overruns), (0, 1));
        let by_anthropic = counted.held_short.and_then(|held| held[1]);
        assert_eq!(by_anthropic, Some((150_000, 1)));
    }
}

/// The host refuses the cancel of a run that was taken up again and met its bound. The next try asks for its end ahead of any model.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_was_taken_up_again_holds_the_next_one_where_its_cancel_is_refused() {
    let producer = Arc::new(ProducerState::default());
    producer.cancel_errors.lock().unwrap().push_back(refused());
    let (handler, store, _dir) = taken_up_again(&producer, None, None).await;
    later(545).await;
    wait_for_idle(&store).await;
    wait_for_reattach_to_finish(&handler).await;
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1"]);

    producer.cancel_errors.lock().unwrap().push_back(refused());
    fires(&handler, &store, 45_000).await;
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1", "run-1"]);
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
}

/// A run that was over before it was taken up again has its answer ready at the host. The answer is read and stored however long ago the run began, and nothing is cancelled. It rejects a bound that cuts off the reading.
#[tokio::test(flavor = "current_thread")]
async fn the_answer_of_a_run_that_is_over_is_stored_however_old_the_run_is() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir) = held_firing(&producer).await;
    producer.cancel_errors.lock().unwrap().push_back(refused());
    closes_for_two_minutes(&handler).await;
    later(600).await;
    let over = history_summarizer_producer::RunState::Terminal;
    producer.status_results.lock().unwrap().push_back(over);
    open_route(&handler, &dir, 7, ("daemon-test", "ses"));
    call_transform(&handler, big_messages()).await;
    wait_for_count(&producer.await_outputs, 2).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    wait_for_idle(&store).await;
    assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
    assert_eq!(asked_to_end(&producer), ["run-1"]);
}

/// The window of a session is archived over its run, or the session is deleted and begun anew, and the host refuses the cancel. Nothing of the row names the run then. The next try asks for its end ahead of any model all the same.
#[tokio::test(flavor = "current_thread")]
async fn a_run_whose_row_is_gone_holds_the_next_one_until_its_end_is_confirmed() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir) = held_firing(&producer).await;
    for _ in 0..2 {
        producer.cancel_errors.lock().unwrap().push_back(refused());
    }
    handler.cancel_history_summarizer_work("ses");
    join_transform_firing(&handler).await;
    let loaded = store.load("ses").unwrap();
    let mut meta = loaded.meta;
    meta.history_summarizer = meta.history_summarizer.cleared_of_in_flight_firing();
    store
        .commit("ses", loaded.row_version, &loaded.core, &meta)
        .unwrap();
    fires(&handler, &store, 45_000).await;
    assert_eq!(asked_to_end(&producer), ["run-1", "run-1"]);
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);

    producer.block_output.store(false, Ordering::SeqCst);
    fires(&handler, &store, 45_000).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 2);
}

/// A later pass retires the run of a wrapup, whose summary can be stored nowhere, and the host refuses its cancel. The row is free, and the next try still begins no second run until the host confirms the end of the first.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapups_run_whose_cancel_is_refused_has_no_second_one_beside_it() {
    let producer = Arc::new(ProducerState::default());
    for _ in 0..3 {
        producer.cancel_errors.lock().unwrap().push_back(refused());
    }
    let (handler, store, _dir, wrapup) = wrapup_whose_run_waits(&producer, HeldCall::Output).await;
    call_transform(&handler, wrapup_messages(80, 800)).await;
    tokio::time::timeout(TEST_WAIT_BUDGET, wrapup)
        .await
        .expect("the wrapup ends with its run")
        .unwrap();
    // The pass that retired the run can have tried already, and rests then.
    join_transform_firing(&handler).await;
    expire_history_summarizer_backoff(&store);
    let next = call_transform(&handler, wrapup_messages(80, 800)).await;
    assert_eq!(next["history_summarizer"]["fired"], true, "{next}");
    join_transform_firing(&handler).await;
    let asked = asked_to_end(&producer);
    assert!(asked.len() > 1 && asked.iter().all(|run| run == "run-1"));
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
}

/// The two minutes end while the run's first send waits for its route at the host. Nothing is sent, and the next visit begins the run with no rest. It rejects a look at the bound that stands ahead of the connect alone.
#[tokio::test(flavor = "current_thread")]
async fn a_run_whose_two_minutes_end_ahead_of_its_send_is_not_sent() {
    let producer = Arc::new(ProducerState::default());
    producer.block_route.store(true, Ordering::SeqCst);
    let (handler, store, dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let fired = call_transform(&handler, big_messages()).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.routes, 1).await;
    tokio::time::pause();
    handler.unbind_route(test_route(7));
    pass(Duration::from_millis(120_002)).await;
    tokio::time::resume();
    producer.block_route.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    join_transform_firing(&handler).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
    let ended = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(ended.state, HistorySummarizerPhase::Idle);
    assert_eq!(ended.failure_backoff_at_ms, None);
    assert_eq!(ended.model_failures, None);

    open_route(&handler, &dir, 7, ("daemon-test", "ses"));
    let next = call_transform(&handler, big_messages()).await;
    assert_eq!(next["history_summarizer"]["fired"], true, "{next}");
}

/// The answer to a start is lost, and so is the answer to its one repeat: the host can have taken the run, whose id nobody here has. The run is ended by its session in the same try. Where the host does not confirm that, no later try begins a second run until it does. It rejects a try that goes by the time that has passed.
#[tokio::test(flavor = "current_thread")]
async fn no_second_run_begins_beside_a_start_whose_answer_was_lost() {
    use history_summarizer_producer::{HistorySummarizerCallFailure, HistorySummarizerSendOutcome};
    for refusals in [0, 2] {
        let producer = Arc::new(ProducerState::default());
        producer.repeats_unknown.store(true, Ordering::SeqCst);
        for _ in 0..2 {
            let lost = HistorySummarizerCallFailure::untagged(
                HistorySummarizerSendOutcome::OutcomeUnknown,
                "connection_lost",
                "no answer",
            );
            let lost = Err(HistorySummarizerProducerError::Call(lost));
            producer.start_errors.lock().unwrap().push_back(lost);
        }
        for _ in 0..refusals {
            producer.purge_errors.lock().unwrap().push_back(refused());
        }
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        fires(&handler, &store, 45_000).await;
        let lost = producer.sessions.lock().unwrap()[0].clone();
        assert_eq!(*producer.sessions.lock().unwrap(), [&*lost, &*lost]);
        assert_eq!(*producer.purges.lock().unwrap(), [&*lost]);

        if refusals > 0 {
            fires(&handler, &store, 45_000).await;
            assert_eq!(*producer.purges.lock().unwrap(), [&*lost, &*lost]);
            let started = producer.starts.load(Ordering::SeqCst);
            assert_eq!(started, 2, "the lost run can be at work still");
        }
        fires(&handler, &store, 45_000).await;
        assert_eq!(producer.starts.load(Ordering::SeqCst), 3, "{refusals}");
        let ends = producer.purges.lock().unwrap().clone();
        assert!(ends.iter().all(|ended| *ended == lost), "{ends:?}");
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
    }
}

/// The answer to a start is lost, and the two minutes behind the close of the session's last route end ahead of its repeat. The repeat is not sent, since it could begin the run for nobody, and the run that the first can have begun is ended by its session. It rejects a look ahead of the first send alone.
#[tokio::test(flavor = "current_thread")]
async fn a_start_is_not_repeated_behind_the_two_minutes_and_is_ended_by_its_session() {
    use history_summarizer_producer::{HistorySummarizerCallFailure, HistorySummarizerSendOutcome};
    let producer = Arc::new(ProducerState::default());
    producer.repeats_unknown.store(true, Ordering::SeqCst);
    producer.block_start.store(true, Ordering::SeqCst);
    let lost = HistorySummarizerCallFailure::untagged(
        HistorySummarizerSendOutcome::OutcomeUnknown,
        "connection_lost",
        "no answer",
    );
    let lost = Err(HistorySummarizerProducerError::Call(lost));
    producer.start_errors.lock().unwrap().push_back(lost);
    let (handler, _store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    call_transform(&handler, big_messages()).await;
    wait_for_count(&producer.starts, 1).await;
    tokio::time::pause();
    handler.unbind_route(test_route(7));
    pass(Duration::from_millis(120_002)).await;
    tokio::time::resume();
    producer.block_start.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    join_transform_firing(&handler).await;
    let sent = producer.sessions.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(*producer.purges.lock().unwrap(), sent);
}

/// A start that the host refused began no run. Nothing is ended for it, in this try or the next, and the next model of the chain is asked in the same try.
#[tokio::test(flavor = "current_thread")]
async fn a_start_that_the_host_refused_is_not_ended() {
    let producer = Arc::new(ProducerState::default());
    for _ in 0..2 {
        let refused = history_summarizer_producer::host_terminal_for_test("provider_unavailable");
        producer
            .start_errors
            .lock()
            .unwrap()
            .push_back(Err(refused));
    }
    let config = DaemonConfig {
        model_chain: vec!["anthropic/model".to_owned(), "openai/model".to_owned()],
        ..default_test_config()
    };
    let (handler, store, _dir, _project) = handler_with_store(Arc::clone(&producer), config);
    fires(&handler, &store, 45_000).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 2);
    fires(&handler, &store, 45_000).await;
    assert_eq!(producer.starts.load(Ordering::SeqCst), 3);
    assert!(producer.purges.lock().unwrap().is_empty());
    assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
}

/// The session is deleted while the answer to its run's start is under way, and that answer does not come in the two seconds that the delete gives it. The run is ended by its session. The host refuses that run's session from then on, and the deleted session goes on: its next run, the first of its new row, has a session of its own. It rejects an ID that is the firing's number alone.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_ends_an_unanswered_start_by_its_session_and_the_next_run_has_another() {
    let producer = Arc::new(ProducerState::default());
    producer.block_start.store(true, Ordering::SeqCst);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    call_transform(&handler, big_messages()).await;
    wait_for_count(&producer.starts, 1).await;
    source_capture_tests::delete_session(&handler, "ses").await;
    join_transform_firing(&handler).await;
    let begun = producer.sessions.lock().unwrap().clone();
    assert_eq!(*producer.purges.lock().unwrap(), begun);
    assert!(producer.cancels.lock().unwrap().is_empty());

    producer.block_start.store(false, Ordering::SeqCst);
    fires(&handler, &store, 45_000).await;
    let row = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(row.firing_seq, 1, "the new row counts from one");
    let sessions = producer.sessions.lock().unwrap().clone();
    assert_eq!(sessions.len(), 2);
    assert_ne!(sessions[0], sessions[1], "the host refuses the first");
    assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
}
