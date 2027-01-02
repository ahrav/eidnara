use super::*;
use crate::history_summarizer_archive::{HALF_CAP_BLOCKS, WINDOW_CAP_BLOCKS};

fn window(last: u64) -> Vec<IngressMessage> {
    (1..=last)
        .map(|ordinal| {
            ck(
                &format!("m{ordinal}"),
                ordinal,
                &format!("message {ordinal}"),
            )
        })
        .collect()
}

async fn pass(handler: &Handler, messages: &[IngressMessage]) -> Value {
    call_transform_request(
        handler,
        request_with_usage(messages.to_vec(), 1_000, 200_000),
    )
    .await
}

async fn wait_for_phase(store: &MemoryStore, phase: HistorySummarizerPhase) {
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    while store.load("ses").unwrap().meta.history_summarizer.state != phase {
        assert!(
            std::time::Instant::now() < deadline,
            "history_summarizer did not reach {phase:?}"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
}

fn chunk_range(store: &MemoryStore) -> memory_store::HistorySummarizerChunkRange {
    store
        .load("ses")
        .unwrap()
        .meta
        .history_summarizer
        .chunk_range
        .expect("the firing records its chunk")
}

#[tokio::test(flavor = "current_thread")]
async fn a_published_cap_firing_fires_again_only_once_the_uncovered_window_reaches_the_cap() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let last = WINDOW_CAP_BLOCKS as u64 + 100;
    let first = pass(&handler, &window(last)).await;
    assert_eq!(
        first["history_summarizer"]["reason"], "window_cap",
        "{first}"
    );
    let covered = last - HALF_CAP_BLOCKS as u64;
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    while store.max_history_segment_end_ordinal("ses").unwrap() < covered as i64
        || store.load("ses").unwrap().meta.history_summarizer.state != HistorySummarizerPhase::Idle
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the cap firing did not publish through the cut"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
    assert_eq!(
        store.max_history_segment_end_ordinal("ses").unwrap(),
        covered as i64
    );

    let starts = producer.starts.load(Ordering::SeqCst);
    for grown in [last + 2, covered + WINDOW_CAP_BLOCKS as u64 - 1] {
        let response = pass(&handler, &window(grown)).await;
        assert_ne!(
            response["history_summarizer"]["fired"], true,
            "{grown} messages: {response}"
        );
        assert_eq!(
            producer.starts.load(Ordering::SeqCst),
            starts,
            "{grown} messages start a producer run"
        );
    }

    producer.block_output.store(true, Ordering::SeqCst);
    let rearmed = pass(&handler, &window(covered + WINDOW_CAP_BLOCKS as u64)).await;
    assert_eq!(
        rearmed["history_summarizer"]["reason"], "window_cap",
        "{rearmed}"
    );
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    assert_eq!(chunk_range(&store).from_ordinal, covered + 1);
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
}

/// A run can be published while a request is on its way. The next window begins behind that one, so no run ends on the
/// last message of this one, though no other message of it can end one.
#[tokio::test(flavor = "current_thread")]
async fn a_window_behind_an_older_summary_begins_no_run_that_ends_on_its_last_message() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    store
        .replace_history_segments("ses", &[stored_comp(1, 1, 2, "m2", "S0")])
        .unwrap();
    let booted = pass(&handler, &window(4)).await;
    assert_eq!(booted["boundary"]["mid"], "m2", "{booted}");
    store
        .append_history_segments("ses", &[stored_comp(2, 3, 4, "m4", "S1")])
        .unwrap();

    let mut messages = window(4);
    messages.push(assistant_tool_call("call-5", 5));
    messages.push(tool_result("result-5", 6, "ok"));
    let sent = |from: usize, boundary: &Value| {
        let mut request = request_with_usage(messages[from..].to_vec(), 1_000, 200_000);
        request["boundary"] = boundary.clone();
        request["suffix_follows"] = json!(true);
        request
    };
    let older = call_transform_request(&handler, sent(1, &booted["boundary"])).await;
    assert_eq!(older["boundary"]["mid"], "m4", "{older}");
    assert_ne!(older["history_summarizer"]["fired"], true, "{older}");
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0, "{older}");

    let newest = call_transform_request(&handler, sent(3, &older["boundary"])).await;
    assert_eq!(newest["history_summarizer"]["fired"], true, "{newest}");
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    let range = chunk_range(&store);
    assert_eq!((range.from_ordinal, range.to_ordinal), (5, 6));
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
}

/// The pass that sees an undo removes the summaries of the messages that are gone, so a run that it begins stands behind
/// the summary that stays.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_that_undoes_its_folds_begins_a_run_behind_the_one_that_stays() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    store
        .replace_history_segments(
            "ses",
            &[
                stored_comp(1, 1, 2, "m2", "S0"),
                stored_comp(2, 3, 4, "m4", "S1"),
            ],
        )
        .unwrap();
    let booted = pass(&handler, &window(6)).await;
    assert_eq!(booted["action"], "HARD", "{booted}");
    assert_eq!(booted["boundary"]["mid"], "m4", "{booted}");

    let mut branch = window(WINDOW_CAP_BLOCKS as u64 + 100).split_off(1);
    for (index, message) in branch.iter_mut().enumerate().skip(1) {
        let ordinal = index as u64 + 2;
        *message = ck(
            &format!("n{ordinal}"),
            ordinal,
            &format!("another way {ordinal}"),
        );
    }
    let mut undone = request_with_usage(branch, 1_000, 200_000);
    undone["boundary"] = json!({"mid": "m2", "sequence": 1});
    let folded = call_transform_request(&handler, undone).await;
    assert_eq!(folded["action"], "HARD", "{folded}");
    assert_eq!(folded["boundary"]["mid"], "m2", "{folded}");
    assert_eq!(
        folded["history_summarizer"]["reason"], "window_cap",
        "{folded}"
    );
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    assert_eq!(chunk_range(&store).from_ordinal, 3);
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
}

fn wrapup_command() -> Value {
    json!({
        "method": "session.wrapup",
        "session_id": "ses",
        "keep": 5,
        "command_id": "between",
    })
}

/// A request that says that its session was switched leaves the summaries that it disproves to the next one. Between the
/// two a wrapup would count from their end. It starts no run and records no result, so the same command begins behind the
/// summary that stays once the second pass is over.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapup_ahead_of_a_removal_that_waits_asks_for_another_try() {
    // Whether what stands behind the end of the summary that is to go is more than the wrapup keeps.
    for last in [82, 12] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        store
            .replace_history_segments(
                "ses",
                &[
                    stored_comp(1, 1, 2, "m2", "S0"),
                    stored_comp(2, 3, 8, "m8", "S1"),
                ],
            )
            .unwrap();
        let booted = pass(&handler, &window(10)).await;
        assert_eq!(booted["boundary"]["mid"], "m8", "{booted}");

        let mut branch = vec![ck("m2", 2, "message 2")];
        branch.extend((3..=last).map(|ordinal| {
            let text = format!("another way {ordinal} {}", "word ".repeat(800));
            ck(&format!("n{ordinal}"), ordinal, &text)
        }));
        let mut undone = request_with_usage(branch, 1_000, 200_000);
        undone["boundary"] = json!({"mid": "m2", "sequence": 1});
        let mut switched = undone.clone();
        switched["lineage_switched"] = json!(true);
        switched["descent_edge_id"] = json!(1);
        switched["prior_conversation_key"] = json!("prior");
        switched["prior_epoch"] = json!(1);
        switched["new_epoch"] = json!(2);
        switched["constituents"] = json!([["prior", "ses", 2]]);
        let deferred = call_transform_request(&handler, switched).await;
        assert_eq!(deferred["reconcile_pending"], true, "{deferred}");

        let early = tool_body(
            handler
                .dispatch_value(test_route(7), wrapup_command())
                .await,
        );
        assert_eq!(early["disposition"], "retryable", "{last}: {early}");
        assert_eq!(producer.starts.load(Ordering::SeqCst), 0, "{last}: {early}");
        assert!(
            store
                .load_wrapup_command("ses", "between")
                .unwrap()
                .is_none()
        );
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 2);

        let folded = call_transform_request(&handler, undone).await;
        assert_eq!(folded["reconcile_pending"], false, "{folded}");
        let later = tool_body(
            handler
                .dispatch_value(test_route(7), wrapup_command())
                .await,
        );
        assert_eq!(later["disposition"], "completed", "{last}: {later}");
        let stored = store.load_history_segments("ses").unwrap();
        assert_eq!(stored[0].end_message_id, "m2#0", "{last}: {later}");
        assert_eq!(stored[1].start_message, 3, "{last}: {later}");
        assert!(
            stored[1..]
                .iter()
                .all(|segment| segment.end_message_id.starts_with('n')),
            "{last}: {later}"
        );
    }
}

/// A pass can leave summaries to be removed while a wrapup is under way. No further round begins then.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapup_begins_no_round_behind_a_removal_that_waits() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    cache_wrapup_messages(&handler, wrapup_messages(80, 800));
    let marked = Arc::clone(&store);
    *producer.on_await_output.lock().unwrap() = Some(Box::new(move || {
        let mut loaded = marked.load("ses").unwrap();
        loaded.core.reconcile_pending = true;
        marked
            .commit("ses", loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
    }));
    let stopped = tool_body(
        handler
            .dispatch_value(test_route(7), wrapup_command())
            .await,
    );
    assert_eq!(stopped["disposition"], "retryable", "{stopped}");
    assert_eq!(stopped["reason"], "snapshot_stale", "{stopped}");
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1, "{stopped}");
    assert!(!store.load_history_segments("ses").unwrap().is_empty());
    assert!(
        store
            .load_wrapup_command("ses", "between")
            .unwrap()
            .is_none()
    );
}

/// An edit can take the last block out of the message that the newest summary ends on, and leave the message. The summary
/// covers it by its number as before, so no pass marks a removal that never comes, and the session folds on.
#[tokio::test(flavor = "current_thread")]
async fn an_edit_that_drops_the_last_block_under_a_summary_stops_no_folding() {
    let anchors = [
        (4, json!({"mid": "m4", "sequence": 2})),
        (2, json!({"mid": "m2", "sequence": 1})),
        (1, Value::Null),
    ];
    let cases = anchors.into_iter().flat_map(|(first, boundary)| {
        [false, true].map(|suffix_follows| (first, boundary.clone(), suffix_follows))
    });
    for (first, boundary, suffix_follows) in cases {
        let producer = Arc::new(ProducerState::default());
        producer.block_output.store(true, Ordering::SeqCst);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let newest = StoredHistorySegment {
            end_message_id: "m4#1".to_string(),
            ..stored_comp(2, 3, 4, "m4", "S1")
        };
        store
            .replace_history_segments("ses", &[stored_comp(1, 1, 2, "m2", "S0"), newest])
            .unwrap();
        let mut whole = window(6);
        let parts = ["message 4", "its second part"];
        whole[3].ck = WireMessage::from_parts(
            "user",
            parts
                .map(|text| WireBlock::bare(BlockKind::Text { text: text.into() }))
                .to_vec(),
            None,
            ProviderExtras::new(),
            HarnessMeta {
                harness_id: Some("m4".to_string()),
                ..Default::default()
            },
        );
        let booted = pass(&handler, &whole).await;
        assert_eq!(booted["boundary"]["mid"], "m4", "{booted}");

        let edited = window(WINDOW_CAP_BLOCKS as u64 + 100).split_off(first - 1);
        let mut request = request_with_usage(edited, 1_000, 200_000);
        request["boundary"] = boundary.clone();
        request["suffix_follows"] = json!(suffix_follows);
        let mut answers = Vec::new();
        for _ in 0..3 {
            answers.push(
                match call_transform_outcome(&handler, request.clone()).await {
                    PreparedOutcome::Response(bytes) => {
                        let answer: Value = serde_json::from_slice(&bytes).unwrap();
                        json!([answer["reconcile_pending"], answer["boundary"]["mid"]])
                    }
                    refused => json!(format!("{refused:?}")),
                },
            );
        }
        let case = format!("{boundary}, {suffix_follows}");
        assert_eq!(answers, vec![json!([false, "m4"]); 3], "{case}");
        wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
        assert_eq!(chunk_range(&store).from_ordinal, 5, "{case}");
        producer.block_output.store(false, Ordering::SeqCst);
        producer.notify.notify_waiters();
    }
}

/// The same at 95 percent of the model's limit, where a pass waits for its run. The pass that undoes the folds sends the
/// messages in their place, so it has to begin one.
#[tokio::test(flavor = "current_thread")]
async fn at_95_percent_the_pass_that_undoes_its_folds_begins_a_run() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    store
        .replace_history_segments(
            "ses",
            &[
                stored_comp(1, 1, 2, "m2", "S0"),
                stored_comp(2, 3, 4, "m4", "S1"),
            ],
        )
        .unwrap();
    let booted = pass(&handler, &window(6)).await;
    assert_eq!(booted["boundary"]["mid"], "m4", "{booted}");

    let mut branch = vec![ck("m2", 2, "message 2")];
    branch.extend((3..=82).map(|ordinal| {
        let text = format!("another way {ordinal} {}", "word ".repeat(800));
        ck(&format!("n{ordinal}"), ordinal, &text)
    }));
    let mut undone = request_with_usage(branch, 48_000, 50_000);
    undone["boundary"] = json!({"mid": "m2", "sequence": 1});
    let folded = call_transform_request(&handler, undone).await;
    assert_eq!(folded["history_summarizer"]["fired"], true, "{folded}");
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    // The summary of the run stands in the place of the undone one, under the same first number and over the new branch.
    let stored = loop {
        let segments = store.load_history_segments("ses").unwrap();
        let stored: Vec<(i64, String)> = segments
            .into_iter()
            .map(|segment| (segment.start_message, segment.end_message_id))
            .collect();
        let has_ended = stored.iter().any(|(_, end)| end.starts_with('n'));
        if has_ended || std::time::Instant::now() > deadline {
            break stored;
        }
        tokio::time::sleep(TEST_WAIT_POLL).await;
    };
    assert_eq!(stored[0], (1, "m2#0".to_string()), "{stored:?}");
    assert_eq!(stored[1].0, 3, "{stored:?}");
    assert!(
        stored[1..].iter().all(|(_, end)| end.starts_with('n')),
        "{stored:?}"
    );
}

/// The projection retains the cut message after the hook removes its committed identities
/// from the store.
#[tokio::test(flavor = "current_thread")]
async fn the_cap_firing_ends_its_head_on_a_message_with_durable_identities() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
    let cut = messages.len() as u64 - HALF_CAP_BLOCKS as u64;
    {
        let store = Arc::clone(&store);
        *handler
            .between_transform_and_prepare
            .lock()
            .expect("interleave hook mutex") = Some(Box::new(move || {
            let loaded = store.load("ses").unwrap();
            let mid = format!("m{cut}");
            assert!(
                store
                    .all_block_identities_for_test("ses")
                    .contains_key(&mid)
            );
            store
                .commit_with_block_identities_for_test(
                    "ses",
                    loaded.row_version,
                    &loaded.core,
                    &loaded.meta,
                    &memory_store::BlockIdentityDelta {
                        deletes: [mid].into_iter().collect(),
                        ..memory_store::BlockIdentityDelta::default()
                    },
                )
                .unwrap();
        }));
    }

    let first = pass(&handler, &messages).await;
    assert_eq!(
        first["history_summarizer"]["reason"], "window_cap",
        "{first}"
    );
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    let range = chunk_range(&store);
    assert_eq!((range.from_ordinal, range.to_ordinal), (1, cut + 1));
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
}

fn expire_firing_deadline(store: &MemoryStore) {
    let loaded = store.load("ses").unwrap();
    let mut meta = loaded.meta;
    let budget = history_summarizer::completion_wait_budget().as_millis() as i64;
    meta.history_summarizer.fired_at_ms = Some(now_ms() - budget - 1);
    store
        .commit("ses", loaded.row_version, &loaded.core, &meta)
        .unwrap();
}

/// Ordinals of the fixture's original messages that `response` serves, in order.
fn served_ordinals(response: &Value) -> Vec<u64> {
    response["messages"]
        .as_array()
        .expect("the response serves messages")
        .iter()
        .filter_map(|message| {
            message["meta"]["harness_id"]
                .as_str()?
                .strip_prefix('m')?
                .parse()
                .ok()
        })
        .collect()
}

fn rendered(store: &MemoryStore) -> Option<memory_store::HistorySegmentEdge> {
    store.coverage_snapshot("ses", None, &[]).unwrap().rendered
}

async fn stalled_firing_at_the_cap(
    producer: &Arc<ProducerState>,
) -> (
    Handler,
    Arc<MemoryStore>,
    tempfile::TempDir,
    Vec<IngressMessage>,
) {
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, dir, _project) =
        handler_with_store(Arc::clone(producer), default_test_config());
    let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
    let first = pass(&handler, &messages).await;
    assert_eq!(first["history_summarizer"]["fired"], true, "{first}");
    assert_eq!(first["history_summarizer"]["reason"], "window_cap");
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    expire_firing_deadline(&store);
    (handler, store, dir, messages)
}

/// An ordinary segment is published and folded first, so the HARD after the archive can only
/// come from the archive: the pass that archives moves no boundary, the next pass folds the
/// archive with a HARD and leaves half the cap, and the next firing starts after the archive.
#[tokio::test(flavor = "current_thread")]
async fn a_stalled_summarizer_archives_the_window_to_half_the_cap_through_the_next_hard() {
    let producer = Arc::new(ProducerState::default());
    producer
        .outputs
        .lock()
        .unwrap()
        .push_back(history_summarizer_output(1, 10, "ordinary arc"));
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
    let ordinary = pass(&handler, &messages).await;
    assert_eq!(
        ordinary["history_summarizer"]["reason"], "window_cap",
        "{ordinary}"
    );
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    while store.load_history_segments("ses").unwrap().is_empty()
        || store.load("ses").unwrap().meta.history_summarizer.state != HistorySummarizerPhase::Idle
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the ordinary segment was not published"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
    producer.block_output.store(true, Ordering::SeqCst);
    let first_fold = pass(&handler, &messages).await;
    assert_eq!(first_fold["action"], "HARD", "{first_fold}");
    assert_eq!(
        first_fold["history_summarizer"]["reason"], "window_cap",
        "{first_fold}"
    );
    let before = rendered(&store).expect("the ordinary segment is rendered");
    assert_eq!(before.end_message, 10);
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    expire_firing_deadline(&store);
    let stalled = store.load("ses").unwrap().meta.history_summarizer;
    let predicate = history_summarizer::publish_predicate(&stalled).unwrap();

    let archiving = pass(&handler, &messages).await;
    assert_eq!(
        archiving["history_summarizer"]["no_fire"], "archived",
        "{archiving}"
    );
    assert_ne!(archiving["action"], "HARD", "{archiving}");
    assert_eq!(
        rendered(&store),
        Some(before),
        "the archive alone moves no boundary"
    );
    let after_archive = store.load("ses").unwrap();
    let summarizer = &after_archive.meta.history_summarizer;
    assert_eq!(summarizer.state, HistorySummarizerPhase::Idle);
    assert_eq!(
        summarizer
            .last_abandon
            .as_ref()
            .map(|abandon| (abandon.firing_seq, abandon.reason)),
        Some((
            stalled.firing_seq,
            memory_store::HistorySummarizerAbandonReason::WindowArchived
        ))
    );
    let segments = store.load_history_segments("ses").unwrap();
    assert_eq!(segments.len(), 2);
    let archive = segments.last().unwrap();
    assert_eq!(
        archive.episode_type.as_deref(),
        Some(memory_store::ARCHIVE_EPISODE_TYPE)
    );
    assert_eq!(archive.legacy, 0);
    let end = messages.len() as u64 - HALF_CAP_BLOCKS as u64;
    assert_eq!(
        (archive.start_message, archive.end_message),
        (11, end as i64)
    );
    assert_eq!(archive.end_message_id, format!("m{end}#0"));
    assert_eq!(after_archive.meta.archive_fold_seq, Some(archive.sequence));
    assert_eq!(after_archive.meta.publication_floor_ordinal, Some(end + 1));

    let stale =
        store.publish_history_summarizer_chunk(memory_store::HistorySummarizerPublishRequest {
            session_id: "ses",
            expected_row_version: after_archive.row_version,
            expected_revert_epoch: stalled.expected_revert_epoch,
            predicate: &predicate,
            project_path: "git:proj",
            history_segments: &[stored_comp(0, 11, 13, "m13", "stale summary")],
            events: &[],
            primer_candidates: &[],
            user_memory_candidates: &[],
            publication_floor_ordinal: 14,
            memory_reviewer_nonadmission: None,
            memory_reviewer_activation: None,
            published_at_ms: 0,
        });
    assert!(
        matches!(
            stale,
            Err(memory_store::HistorySummarizerPublishError::InvalidState { .. })
        ),
        "{stale:?}"
    );

    let folding = pass(&handler, &messages).await;
    assert_eq!(folding["action"], "HARD", "{folding}");
    assert_eq!(folding["materialize_reason"], "coverage_fold", "{folding}");
    let boundary = rendered(&store).expect("the HARD renders the archive's end");
    assert_eq!(
        (boundary.sequence, boundary.end_message),
        (archive.sequence, archive.end_message)
    );
    let served = served_ordinals(&folding);
    assert_eq!(
        served,
        (end + 1..=messages.len() as u64).collect::<Vec<_>>(),
        "the HARD serves every message after the archive's end"
    );
    assert_eq!(served.len(), HALF_CAP_BLOCKS);
    assert_eq!(store.load_history_segments("ses").unwrap().len(), 2);
    assert!(
        store
            .load("ses")
            .unwrap()
            .meta
            .history_summarizer
            .last_abandon
            .is_some()
    );

    let grown = window(end + WINDOW_CAP_BLOCKS as u64);
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    loop {
        let response = pass(&handler, &grown).await;
        if response["history_summarizer"]["fired"] == true {
            break;
        }
        assert_eq!(
            response["history_summarizer"]["no_fire"], "busy",
            "{response}"
        );
        assert!(
            std::time::Instant::now() < deadline,
            "no firing followed the archive"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
    // The pass reports a firing when it spawns the task; the task records the firing in the store.
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    let next = store.load("ses").unwrap().meta.history_summarizer;
    assert!(next.firing_seq > stalled.firing_seq);
    assert_eq!(
        next.chunk_range.map(|range| range.from_ordinal),
        Some(end + 1)
    );
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
}

/// An idle summarizer in failure backoff cannot fire, so a capped window is archived without
/// ending a firing and the next pass folds it with a HARD.
#[tokio::test(flavor = "current_thread")]
async fn an_idle_summarizer_in_backoff_archives_the_capped_window() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let quiet = pass(&handler, &window(10)).await;
    assert_ne!(quiet["history_summarizer"]["fired"], true, "{quiet}");
    let loaded = store.load("ses").unwrap();
    let mut meta = loaded.meta;
    meta.history_summarizer.failure_backoff_at_ms = Some(now_ms() + 3_600_000);
    store
        .commit("ses", loaded.row_version, &loaded.core, &meta)
        .unwrap();

    let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
    let archiving = pass(&handler, &messages).await;
    assert_eq!(
        archiving["history_summarizer"]["no_fire"], "archived",
        "{archiving}"
    );
    let end = messages.len() as u64 - HALF_CAP_BLOCKS as u64;
    let segments = store.load_history_segments("ses").unwrap();
    assert_eq!(
        segments
            .iter()
            .map(|segment| (
                segment.start_message,
                segment.end_message,
                segment.is_archive()
            ))
            .collect::<Vec<_>>(),
        [(1, end as i64, true)]
    );
    let summarizer = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(summarizer.state, HistorySummarizerPhase::Idle);
    assert_eq!(summarizer.last_abandon, None);

    let folding = pass(&handler, &messages).await;
    assert_eq!(folding["action"], "HARD", "{folding}");
    assert_eq!(
        served_ordinals(&folding),
        (end + 1..=messages.len() as u64).collect::<Vec<_>>()
    );
    assert_eq!(
        store.load("ses").unwrap().meta.history_summarizer.state,
        HistorySummarizerPhase::Idle,
        "no firing starts while the backoff holds"
    );
}

/// The window of the case above, where the harness alone summarizes the session: with `compaction.edits`, and under its
/// own fold authority.
#[tokio::test(flavor = "current_thread")]
async fn a_capped_window_is_neither_summarized_nor_archived_where_the_harness_alone_summarizes() {
    for compaction_edits in [true, false] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let config = DaemonConfig {
            compaction_enabled: false,
            compaction_edits,
            ..default_test_config()
        };
        super::fold_authority_handler_tests::bind_with(&handler, &project, 7, config);
        pass(&handler, &window(10)).await;
        let loaded = store.load("ses").unwrap();
        assert_eq!(loaded.meta.eidnara_folds, Some(compaction_edits));
        let mut meta = loaded.meta;
        meta.history_summarizer.failure_backoff_at_ms = Some(now_ms() + 3_600_000);
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();

        let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
        for _ in 0..2 {
            let capped = pass(&handler, &messages).await;
            assert_eq!(capped["boundary"], Value::Null, "{capped}");
            assert_eq!(
                served_ordinals(&capped),
                (1..=messages.len() as u64).collect::<Vec<_>>()
            );
        }
        assert!(store.load_history_segments("ses").unwrap().is_empty());
        assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
        assert_eq!(producer.connects.load(Ordering::SeqCst), 0);
    }
}

/// The archive judges the cooldown by a clock read after the load: by the pass's own, an hour that a run stored while the pass waited for it reads as over, and the window stays.
#[tokio::test(flavor = "current_thread")]
async fn a_capped_window_is_archived_behind_a_run_that_failed_in_the_pass_s_wait_for_an_hour() {
    let archiving = emergency_pass_behind_a_run_that_fails_for_an_hour(
        "ses-capped-failed-in-the-wait",
        window(WINDOW_CAP_BLOCKS as u64 + 100),
    )
    .await;
    assert_eq!(
        archiving["history_summarizer"]["no_fire"], "archived",
        "{archiving}"
    );
}

/// An archive starts behind the newest stored fold. Where the window shows that this one moved, nothing is
/// archived, and the next pass removes the fold.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_that_moved_behind_the_pass_holds_the_archive_back() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    pass(&handler, &window(10)).await;
    let loaded = store.load("ses").unwrap();
    let mut meta = loaded.meta;
    meta.history_summarizer.failure_backoff_at_ms = Some(now_ms() + 3_600_000);
    store
        .commit("ses", loaded.row_version, &loaded.core, &meta)
        .unwrap();
    // It ends on m2 under the number 3.
    let moved = StoredHistorySegment {
        start_message_id: "m1#0".to_string(),
        ..stored_comp(1, 1, 3, "m2", "moved")
    };
    let hook_store = Arc::clone(&store);
    *handler.between_transform_and_prepare.lock().unwrap() = Some(Box::new(move || {
        hook_store.append_history_segments("ses", &[moved]).unwrap();
    }));
    let stored = || {
        let segments = store.load_history_segments("ses").unwrap();
        let shapes = segments.iter().map(|segment| {
            (
                segment.start_message,
                segment.end_message,
                segment.is_archive(),
            )
        });
        shapes.collect::<Vec<_>>()
    };

    let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
    let held = pass(&handler, &messages).await;
    assert_ne!(held["history_summarizer"]["no_fire"], "archived", "{held}");
    assert_eq!(stored(), [(1, 3, false)]);
    let next = pass(&handler, &messages).await;
    assert_eq!(next["status"], "ok", "{next}");
    assert!(!stored().contains(&(1, 3, false)), "{next}");
}

/// The archive drops the answer of the run that stalled, so that run is cancelled at the producer. Its end writes no
/// other reason over the archive's. The pass waits for no end of that run: with the cancel unanswered it is answered
/// while a paused clock stands, and the firing is still there.
#[tokio::test(flavor = "current_thread")]
async fn an_archive_cancels_the_run_of_the_firing_it_ends() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, messages) = stalled_firing_at_the_cap(&producer).await;
    producer.block_cancel.store(true, Ordering::SeqCst);
    tokio::time::pause();
    let began = tokio::time::Instant::now();
    let archiving = pass(&handler, &messages).await;
    assert_eq!(began.elapsed(), Duration::ZERO);
    let live = &handler.live_history_summarizer_sessions;
    assert!(live.lock().unwrap().contains_key("ses"));
    tokio::time::resume();
    producer.block_cancel.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    assert_eq!(
        archiving["history_summarizer"]["no_fire"], "archived",
        "{archiving}"
    );
    wait_for_the_cancelled_firing_to_end(&handler, 0).await;
    assert_eq!(*producer.cancels.lock().unwrap(), [first_run(&producer)]);
    let after = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(after.state, HistorySummarizerPhase::Idle);
    assert_eq!(
        after.last_abandon.map(|abandon| abandon.reason),
        Some(memory_store::HistorySummarizerAbandonReason::WindowArchived)
    );
    // An abandon by the firing would set these.
    assert_eq!(after.failure_backoff_at_ms, None);
    assert_eq!(after.last_failure, None);
}

/// The first model's run is over when its firing is cancelled ahead of the next model: one that answered gets no cancel,
/// and one that failed keeps the one that its failure got.
#[tokio::test(flavor = "current_thread")]
async fn a_firing_cancelled_between_two_models_cancels_no_run_that_is_over() {
    for failed in [false, true] {
        let producer = Arc::new(ProducerState::default());
        if failed {
            let permanent = HistorySummarizerProducerError::RunFailed {
                run_id: "run-1".to_string(),
                detail: "the model refused".to_string(),
                classification: Some(history_summarizer_producer::ErrorClassification {
                    class: history_summarizer_producer::ErrorClass::Permanent,
                    retry_after_secs: None,
                    scope: host_runtime::model_execution::protocol::ErrorScope::Model,
                }),
                class_field_present: true,
            };
            producer
                .await_results
                .lock()
                .unwrap()
                .push_back(Err(permanent));
        } else {
            let unusable = "no document".to_string();
            producer.outputs.lock().unwrap().push_back(unusable);
        }
        producer.block_close_attempt.store(true, Ordering::SeqCst);
        let config = DaemonConfig {
            model_chain: vec!["test/model".to_string(), "test/fallback".to_string()],
            ..default_test_config()
        };
        let (handler, _store, _dir, _project) = handler_with_store(Arc::clone(&producer), config);
        call_transform(&handler, big_messages()).await;
        wait_for_count(&producer.close_attempts, 1).await;
        let ended = if failed {
            vec![first_run(&producer)]
        } else {
            vec![]
        };
        assert_eq!(*producer.cancels.lock().unwrap(), ended, "failed: {failed}");

        handler.cancel_history_summarizer_work("ses");
        wait_for_the_cancelled_firing_to_end(&handler, 0).await;
        assert_eq!(*producer.cancels.lock().unwrap(), ended, "failed: {failed}");
        assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
    }
}

/// The run fails, and so does the cancel that its firing sends for that, so it may still be at work. A cancel of the firing
/// that comes while the producer closes tries once more.
#[tokio::test(flavor = "current_thread")]
async fn a_firing_cancelled_behind_a_cancel_that_failed_tries_once_more() {
    let producer = Arc::new(ProducerState::default());
    let failed = || HistorySummarizerProducerError::Protocol("no answer".to_string());
    producer
        .await_results
        .lock()
        .unwrap()
        .push_back(Err(failed()));
    producer.cancel_errors.lock().unwrap().push_back(failed());
    producer.block_close.store(true, Ordering::SeqCst);
    let (handler, _store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    call_transform(&handler, big_messages()).await;
    wait_for_count(&producer.closes, 1).await;
    assert_eq!(*producer.cancels.lock().unwrap(), [first_run(&producer)]);

    handler.cancel_history_summarizer_work("ses");
    wait_for_count(&producer.closes, 2).await;
    producer.block_close.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    wait_for_the_cancelled_firing_to_end(&handler, 0).await;
    let run = first_run(&producer);
    assert_eq!(*producer.cancels.lock().unwrap(), [run.clone(), run]);
}

/// The run was cancelled once already, behind a write of its name that found no row or behind a second look that failed. A
/// cancel of the firing that comes while the producer closes sends a second one only where the first failed.
#[tokio::test(flavor = "current_thread")]
async fn a_firing_cancelled_behind_the_end_of_its_run_cancels_it_only_where_that_failed() {
    for (is_unwritten, failed_first) in [(true, false), (true, true), (false, false), (false, true)]
    {
        let case = format!("unwritten {is_unwritten}, failed first {failed_first}");
        let producer = Arc::new(ProducerState::default());
        producer.block_start.store(is_unwritten, Ordering::SeqCst);
        producer.block_close.store(true, Ordering::SeqCst);
        let lost = || HistorySummarizerProducerError::Protocol("no answer".to_string());
        if !is_unwritten {
            let looks = [HistorySummarizerProducerError::TimedOut, lost()].map(Err);
            producer.await_results.lock().unwrap().extend(looks);
        }
        if failed_first {
            producer.cancel_errors.lock().unwrap().push_back(lost());
        }
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        call_transform(&handler, big_messages()).await;
        wait_for_count(&producer.starts, 1).await;
        if is_unwritten {
            store
                .delete_session("ses", project.to_str().unwrap())
                .unwrap();
            producer.block_start.store(false, Ordering::SeqCst);
            producer.notify.notify_waiters();
        }
        wait_for_count(&producer.closes, 1).await;
        let run = first_run(&producer);
        assert_eq!(
            *producer.cancels.lock().unwrap(),
            std::slice::from_ref(&run),
            "{case}"
        );

        handler.cancel_history_summarizer_work("ses");
        if failed_first {
            wait_for_count(&producer.closes, 2).await;
        }
        producer.block_close.store(false, Ordering::SeqCst);
        producer.notify.notify_waiters();
        wait_for_the_cancelled_firing_to_end(&handler, 0).await;
        let cancels = producer.cancels.lock().unwrap().clone();
        assert_eq!(cancels, vec![run; 1 + usize::from(failed_first)], "{case}");
    }
}

/// A followed run that is over when the cancel comes: the runner has it no more, it answered, or it failed and was
/// cancelled for that. It gets no further cancel, but for one whose own cancel failed, which can still be at work.
#[tokio::test(flavor = "current_thread")]
async fn a_reattach_cancelled_behind_the_end_of_its_run_cancels_it_only_where_that_failed() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum End {
        Missing,
        Answered,
        Cancelled,
        CancelFailed,
    }
    for (end, ahead, behind) in [
        (End::Missing, 0, 0),
        (End::Answered, 0, 0),
        (End::Cancelled, 1, 1),
        (End::CancelFailed, 1, 2),
    ] {
        let producer = Arc::new(ProducerState::default());
        producer.block_close.store(true, Ordering::SeqCst);
        let failed = || HistorySummarizerProducerError::Protocol("no answer".to_string());
        match end {
            End::Missing => {
                let missing = RunState::Missing {
                    detail: Some("gone".to_string()),
                };
                producer.status_results.lock().unwrap().push_back(missing);
            }
            End::Answered => {}
            End::Cancelled | End::CancelFailed => {
                let mut results = producer.await_results.lock().unwrap();
                results.push_back(Err(failed()));
            }
        }
        if end == End::CancelFailed {
            producer.cancel_errors.lock().unwrap().push_back(failed());
        }
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        seed_history_summarizer_phase(&store, HistorySummarizerPhase::AwaitingProducer);
        let response = call_transform(&handler, big_messages()).await;
        let no_fire = &response["history_summarizer"]["no_fire"];
        assert_eq!(no_fire, "reattaching", "{end:?}");
        wait_for_count(&producer.closes, 1).await;
        assert_eq!(producer.cancels.lock().unwrap().len(), ahead, "{end:?}");

        handler.cancel_history_summarizer_work("ses");
        if behind > ahead {
            wait_for_count(&producer.closes, 2).await;
        }
        producer.block_close.store(false, Ordering::SeqCst);
        producer.notify.notify_waiters();
        wait_for_reattach_to_finish(&handler).await;
        let cancels = producer.cancels.lock().unwrap().clone();
        assert_eq!(
            cancels,
            vec!["producer-session:run-stale"; behind],
            "{end:?}"
        );
    }
}

/// A cancelled firing writes no end of its run, also where its row still holds the run.
#[tokio::test(flavor = "current_thread")]
async fn a_cancelled_firing_leaves_the_row_that_holds_its_run() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir) = held_firing(&producer).await;
    let held = store.load("ses").unwrap();
    assert_eq!(
        held.meta.history_summarizer.state,
        HistorySummarizerPhase::AwaitingProducer
    );
    handler.cancel_history_summarizer_work("ses");
    wait_for_the_cancelled_firing_to_end(&handler, 0).await;
    assert_eq!(*producer.cancels.lock().unwrap(), [first_run(&producer)]);
    let after = store.load("ses").unwrap();
    assert_eq!(after.row_version, held.row_version);
    assert_eq!(after.meta, held.meta);
}

/// A fallback chain persists an idle state in backoff before it closes the rejected attempt and
/// fires its next model. An archive in that gap ends the chain, so the first model's run is the
/// only one.
#[tokio::test(flavor = "current_thread")]
async fn an_archive_between_fallback_models_ends_the_chain_before_its_next_run() {
    let producer = Arc::new(ProducerState::default());
    producer.outputs.lock().unwrap().push_back(
        history_summarizer_output(1, 10, "rejected arc").replace(
            r#"episode_type="feature""#,
            &format!(r#"episode_type="{}""#, memory_store::ARCHIVE_EPISODE_TYPE),
        ),
    );
    producer.block_close_attempt.store(true, Ordering::SeqCst);
    let config = DaemonConfig {
        model_chain: vec!["test/model".to_string(), "test/fallback".to_string()],
        ..default_test_config()
    };
    let (handler, store, _dir, _project) = handler_with_store(Arc::clone(&producer), config);
    let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
    let first = pass(&handler, &messages).await;
    assert_eq!(
        first["history_summarizer"]["reason"], "window_cap",
        "{first}"
    );
    wait_for_count(&producer.close_attempts, 1).await;
    let rejected = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(rejected.state, HistorySummarizerPhase::Idle);
    assert!(
        rejected
            .failure_backoff_at_ms
            .is_some_and(|backoff_at_ms| backoff_at_ms > now_ms()),
        "{rejected:?}"
    );
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);

    let archiving = pass(&handler, &messages).await;
    assert_eq!(
        archiving["history_summarizer"]["no_fire"], "archived",
        "{archiving}"
    );

    producer.block_close_attempt.store(false, Ordering::SeqCst);
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    while handler
        .live_history_summarizer_sessions
        .lock()
        .unwrap()
        .contains_key("ses")
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the fallback chain did not end"
        );
        producer.notify.notify_waiters();
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
    assert_eq!(
        producer.starts.load(Ordering::SeqCst),
        1,
        "the first model's run is the only one"
    );
    let after = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(after.state, HistorySummarizerPhase::Idle);
    assert_eq!(after.firing_seq, rejected.firing_seq);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_publication_that_commits_before_the_archive_leaves_the_archive_refused() {
    let producer = Arc::new(ProducerState::default());
    producer
        .outputs
        .lock()
        .unwrap()
        .push_back(history_summarizer_output(
            1,
            3,
            "published before the archive",
        ));
    let (handler, store, _dir, messages) = stalled_firing_at_the_cap(&producer).await;
    let hook_producer = Arc::clone(&producer);
    store.set_before_history_archive_hook(Box::new(move |store| {
        hook_producer.block_output.store(false, Ordering::SeqCst);
        hook_producer.notify.notify_waiters();
        let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
        while store.load_history_segments("ses").unwrap().is_empty() {
            assert!(
                std::time::Instant::now() < deadline,
                "the firing did not publish"
            );
            std::thread::sleep(TEST_WAIT_POLL);
        }
    }));

    let response = pass(&handler, &messages).await;
    assert_ne!(
        response["history_summarizer"]["no_fire"], "archived",
        "{response}"
    );
    let loaded = store.load("ses").unwrap();
    let segments = store.load_history_segments("ses").unwrap();
    assert_eq!(
        segments
            .iter()
            .map(|segment| (segment.start_message, segment.end_message))
            .collect::<Vec<_>>(),
        [(1, 3)]
    );
    assert!(
        segments
            .iter()
            .all(|segment| segment.episode_type.as_deref()
                != Some(memory_store::ARCHIVE_EPISODE_TYPE))
    );
    assert_eq!(loaded.meta.archive_fold_seq, None);
    assert_eq!(loaded.meta.history_summarizer.last_abandon, None);
}

/// At the cap the firing's eligible head reaches through the half-cap cut, so its chunk
/// starts at the window's first message and ends no earlier than the cut.
#[tokio::test(flavor = "current_thread")]
async fn a_window_at_the_cap_fires_a_chunk_that_reaches_the_half_cap_cut() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let messages = window(WINDOW_CAP_BLOCKS as u64 + 100);
    let first = pass(&handler, &messages).await;
    assert_eq!(first["history_summarizer"]["fired"], true, "{first}");
    assert_eq!(
        first["history_summarizer"]["reason"], "window_cap",
        "{first}"
    );
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    let cut = messages.len() as u64 - HALF_CAP_BLOCKS as u64;
    let range = store
        .load("ses")
        .unwrap()
        .meta
        .history_summarizer
        .chunk_range
        .expect("the firing records its chunk");
    assert_eq!(range.from_ordinal, 1);
    assert!(
        range.to_ordinal >= cut,
        "{range:?} ends before the cut {cut}"
    );
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
}

/// A subagent session under Eidnara fold authority starts no History Summarizer run at the
/// cap, so it publishes no segment and its later passes take no fold. The primary-session
/// test above fires for the same window.
#[tokio::test(flavor = "current_thread")]
async fn a_subagent_window_at_the_cap_fires_no_summarizer_and_takes_no_fold() {
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let mut request = request_with_usage(window(WINDOW_CAP_BLOCKS as u64 + 100), 1_000, 200_000);
    request["is_subagent"] = json!(true);
    for _ in 0..2 {
        let response = call_transform_request(&handler, request.clone()).await;
        assert_eq!(response["status"], "ok", "{response}");
        assert_eq!(
            response["history_summarizer"]["no_fire"], "subagent_session",
            "{response}"
        );
        assert_ne!(response["action"], "HARD", "{response}");
        assert_eq!(response["boundary"], Value::Null, "{response}");
    }
    assert_eq!(
        store.load("ses").unwrap().meta.history_summarizer.state,
        HistorySummarizerPhase::Idle
    );
    assert!(store.load_history_segments("ses").unwrap().is_empty());
}

/// Meta at the cap with a cap-triggered firing in flight, for one and five text blocks per
/// message under production-length message ids, stays within 384 KiB (SB-P47).
#[tokio::test(flavor = "current_thread")]
async fn meta_at_the_cap_with_a_firing_in_flight_stays_within_384_kib() {
    const META_BOUND_BYTES: i64 = 384 * 1024;
    for blocks_per_message in [1_usize, 5] {
        let producer = Arc::new(ProducerState::default());
        producer.block_output.store(true, Ordering::SeqCst);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let message = |ordinal: u64| {
            let texts: Vec<String> = (0..blocks_per_message)
                .map(|block| format!("message {ordinal} block {block}"))
                .collect();
            let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
            let role = if ordinal.is_multiple_of(2) {
                "assistant"
            } else {
                "user"
            };
            crate::transform::tests::wire_item(
                role,
                &format!("msg_01J9ZQ8F3K7M2P5R6T{ordinal:010}"),
                ordinal,
                &texts,
            )
        };
        let at_cap = (WINDOW_CAP_BLOCKS / blocks_per_message) as u64;
        let mut messages: Vec<IngressMessage> = (1..=at_cap).map(message).collect();
        let first = pass(&handler, &messages).await;
        assert_eq!(
            first["history_summarizer"]["reason"], "window_cap",
            "{first}"
        );
        wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
        messages.push(message(at_cap + 1));
        let committed = pass(&handler, &messages).await;
        assert_eq!(committed["committed"], true, "{committed}");
        let loaded = store.load("ses").unwrap();
        assert!(
            !loaded
                .meta
                .history_summarizer
                .selected_range_identities
                .is_empty()
        );
        let bytes: i64 = store
            .with_fenced_conn_for_test(|tx| {
                tx.query_row(
                    "SELECT length(CAST(meta AS BLOB)) FROM cache_state WHERE session_id = 'ses'",
                    [],
                    |row| row.get(0),
                )
            })
            .unwrap();
        assert!(
            bytes <= META_BOUND_BYTES,
            "{blocks_per_message} blocks per message: meta {bytes} bytes"
        );
        producer.block_output.store(false, Ordering::SeqCst);
        producer.notify.notify_waiters();
    }
}

/// A first pass whose window reaches half the cap is a cold import: it fires the History
/// Summarizer for its oldest span, through the edge before its newest quarter of the cap, at a
/// pressure that fires nothing for a smaller first pass, and numbers its messages from 1 at the
/// submitted head. Once that firing publishes, the covered session no longer imports cold.
#[tokio::test(flavor = "current_thread")]
async fn a_cold_first_pass_at_half_the_cap_fires_for_its_oldest_span() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let last = HALF_CAP_BLOCKS as u64;
    let cold = pass(&handler, &window(last)).await;
    assert_eq!(cold["history_summarizer"]["fired"], true, "{cold}");
    assert_eq!(
        cold["history_summarizer"]["reason"], "cold_import",
        "{cold}"
    );
    wait_for_phase(&store, HistorySummarizerPhase::AwaitingProducer).await;
    let cut = last - HALF_CAP_BLOCKS as u64 / 2;
    let range = chunk_range(&store);
    assert_eq!(range.from_ordinal, 1);
    assert!(
        range.to_ordinal >= cut,
        "{range:?} ends before the cold cut {cut}"
    );
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    while store.max_history_segment_end_ordinal("ses").unwrap() < cut as i64
        || store.load("ses").unwrap().meta.history_summarizer.state != HistorySummarizerPhase::Idle
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the cold firing did not publish through its cut"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
    let starts = producer.starts.load(Ordering::SeqCst);
    let covered = pass(&handler, &window(last + 50)).await;
    assert_eq!(covered["status"], "ok", "{covered}");
    // A null-boundary suffix that meets the stored coverage resolves to its anchor (#824 D10).
    assert!(covered["boundary"].is_object(), "{covered}");
    assert_ne!(
        covered["history_summarizer"]["reason"], "cold_import",
        "{covered}"
    );
    assert_eq!(producer.starts.load(Ordering::SeqCst), starts);
    // So does a cold suffix whose head lies inside the covered span, as after a plugin restart.
    let covered_end = store.max_history_segment_end_ordinal("ses").unwrap();
    let suffix = pass(&handler, &window(last + 50)[100..]).await;
    assert_eq!(suffix["status"], "ok", "{suffix}");
    assert!(suffix["boundary"].is_object(), "{suffix}");
    assert_ne!(
        suffix["history_summarizer"]["reason"], "cold_import",
        "{suffix}"
    );
    assert_eq!(
        store.max_history_segment_end_ordinal("ses").unwrap(),
        covered_end
    );

    let (small_handler, _small_store, _small_dir, _small_project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let small = pass(&small_handler, &window(HALF_CAP_BLOCKS as u64 - 1)).await;
    assert_eq!(small["status"], "ok", "{small}");
    assert_eq!(small["history_summarizer"]["fired"], false, "{small}");
}

/// A consumer that waits for a summary asks the status, which begins no pass. `run_alive` follows the
/// work of this process and not the stored phase, which stands behind a crash too.
#[tokio::test(flavor = "current_thread")]
async fn the_status_says_whether_a_run_of_the_session_is_alive() {
    let is_alive = async |handler: &Handler| {
        let status = tool_body(
            handler
                .handle_session_status_value(
                    test_route(7),
                    &json!({ "method": "session.status", "session_id": "ses" }),
                )
                .await,
        );
        status["history_summarizer"]["run_alive"].as_bool().unwrap()
    };
    for of_earlier_process in [false, true] {
        let producer = Arc::new(ProducerState::default());
        producer
            .outputs
            .lock()
            .unwrap()
            .push_back(history_summarizer_output(1, 3, "a run"));
        producer.block_output.store(true, Ordering::SeqCst);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        if of_earlier_process {
            let messages = big_messages();
            seed_awaiting(&store, &messages);
            assert!(!is_alive(&handler).await, "a stored phase alone is no run");
            let response = call_transform(&handler, messages).await;
            assert_eq!(
                response["history_summarizer"]["no_fire"], "reattaching",
                "{response}"
            );
        } else {
            assert!(!is_alive(&handler).await);
            let response = pass(&handler, &window(WINDOW_CAP_BLOCKS as u64)).await;
            assert_eq!(response["history_summarizer"]["fired"], true, "{response}");
        }
        wait_for_count(&producer.await_outputs, 1).await;
        assert!(is_alive(&handler).await);

        producer.block_output.store(false, Ordering::SeqCst);
        let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
        while is_alive(&handler).await {
            assert!(
                std::time::Instant::now() < deadline,
                "the run is still alive"
            );
            producer.notify.notify_waiters();
            tokio::time::sleep(TEST_WAIT_POLL).await;
        }
        let stored = store.load_history_segments("ses").unwrap();
        assert_eq!(
            stored.len(),
            1,
            "no look took the summary away from the run"
        );
    }
}

/// Within one turn, the harness adds an assistant tool call and its result to the window for
/// each request.
mod request_loop {
    use super::*;

    /// Each assistant message holds this many text parts, so tens of requests reach the window cap.
    const TEXT_PARTS: usize = 38;

    fn user_row() -> Value {
        json!({
            "id": "user-row", "type": "message", "parentId": null,
            "message": { "role": "user", "content": "Read the configuration file.", "timestamp": 1 },
        })
    }

    fn call_row(index: usize, parent: &str) -> Value {
        let mut content: Vec<Value> = (0..TEXT_PARTS)
            .map(|part| json!({ "type": "text", "text": format!("Step {index}.{part} of the plan.") }))
            .collect();
        content.push(json!({
            "type": "toolCall", "id": format!("call-{index}"), "name": "read",
            "arguments": { "path": format!("config-{index}.toml") },
        }));
        json!({
            "id": format!("call-row-{index}"), "type": "message", "parentId": parent,
            "message": {
                "role": "assistant", "content": content,
                "api": "anthropic-messages", "provider": "anthropic", "model": "m",
                "usage": {}, "stopReason": "toolUse", "timestamp": 2 + 2 * index,
            },
        })
    }

    fn result_row(index: usize, text: &str) -> Value {
        json!({
            "id": format!("result-row-{index}"), "type": "message",
            "parentId": format!("call-row-{index}"),
            "message": {
                "role": "toolResult", "toolCallId": format!("call-{index}"), "toolName": "read",
                "content": [{ "type": "text", "text": text }],
                "isError": true, "timestamp": 3 + 2 * index,
            },
        })
    }

    /// A `null` boundary selects all rows; a message boundary selects the suffix starting at the
    /// named row.
    fn window<'a>(rows: &'a [Value], boundary: &Value) -> &'a [Value] {
        let Some(mid) = boundary["mid"].as_str() else {
            return rows;
        };
        let head = rows
            .iter()
            .position(|row| row["id"] == mid)
            .expect("the boundary names a row the consumer holds");
        &rows[head..]
    }

    fn request(rows: &[Value], boundary: &Value) -> Value {
        json!({
            "kind": "transform",
            "boundary": boundary,
            "serializer_profile": "pi",
            "session_id": "ses",
            "render_config": "cfg0",
            "mid_turn": true,
            "tool_present": true,
            "usage": ModuleUsage {
                current_total_input_tokens: 20_000,
                context_limit_tokens: 200_000,
                ..ModuleUsage::default()
            },
            "native_messages": window(rows, boundary),
        })
    }

    async fn pass(
        handler: &Handler,
        store: &MemoryStore,
        rows: &[Value],
        boundary: &Value,
    ) -> Value {
        pass_over(handler, store, rows, boundary, false).await
    }

    /// [`pass`], and with `more_behind` over a window that ends ahead of the harness's array.
    async fn pass_over(
        handler: &Handler,
        store: &MemoryStore,
        rows: &[Value],
        boundary: &Value,
        more_behind: bool,
    ) -> Value {
        let mut sent = request(rows, boundary);
        if more_behind {
            sent["suffix_follows"] = json!(true);
        }
        send(handler, store, sent).await
    }

    /// Sends the request, and waits for what a run that it began publishes.
    async fn send(handler: &Handler, store: &MemoryStore, sent: Value) -> Value {
        let published = store.max_history_segment_end_ordinal("ses").unwrap();
        let response = call_transform_request(handler, sent).await;
        assert_eq!(response["status"], "ok", "{response}");
        if response["history_summarizer"]["fired"] == true {
            let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
            while store.max_history_segment_end_ordinal("ses").unwrap() == published {
                assert!(
                    std::time::Instant::now() < deadline,
                    "the firing did not publish"
                );
                tokio::time::sleep(TEST_WAIT_POLL).await;
            }
        }
        wait_for_idle(store).await;
        response
    }

    fn identity_row(store: &MemoryStore, mid: &str) -> Option<(String, i64)> {
        store
            .with_conn_for_test(|conn| {
                use rusqlite::OptionalExtension;
                conn.query_row(
                    "SELECT identities, scan_version FROM block_identities
                      WHERE session_id = 'ses' AND mid = ?1",
                    [mid],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
            })
            .unwrap()
    }

    fn newest_tag_number(store: &MemoryStore) -> i64 {
        store
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT coalesce(max(tag_number), 0) FROM tags WHERE session_id = 'ses'",
                    [],
                    |row| row.get(0),
                )
            })
            .unwrap()
    }

    /// A run that failed takes nothing out of a native window at the cap: the messages stay in the
    /// request until a run has summarized them, whether or not the consumer holds more of them.
    #[tokio::test(flavor = "current_thread")]
    async fn a_native_window_at_the_cap_keeps_its_messages_behind_a_failed_run() {
        for suffix_follows in [true, false] {
            let (handler, store, _dir, _project) =
                handler_with_store(Arc::new(ProducerState::default()), default_test_config());
            let mut rows = vec![user_row()];
            pass(&handler, &store, &rows, &Value::Null).await;
            let loaded = store.load("ses").unwrap();
            let mut meta = loaded.meta;
            meta.history_summarizer.failure_backoff_at_ms = Some(now_ms() + 3_600_000);
            store
                .commit("ses", loaded.row_version, &loaded.core, &meta)
                .unwrap();
            for index in 0..WINDOW_CAP_BLOCKS / TEXT_PARTS {
                let parent = rows.last().unwrap()["id"].as_str().unwrap().to_string();
                rows.push(call_row(index, &parent));
                rows.push(result_row(index, "The file is empty."));
            }

            for _ in 0..2 {
                let mut capped = request(&rows, &Value::Null);
                capped["suffix_follows"] = json!(suffix_follows);
                let response = call_transform_request(&handler, capped).await;
                assert_eq!(
                    response["history_summarizer"]["no_fire"], "backoff",
                    "{response}"
                );
                assert_eq!(response["boundary"], Value::Null);
                assert!(store.load_history_segments("ses").unwrap().is_empty());
                let sent: Vec<&Value> = rows.iter().map(|row| &row["id"]).collect();
                let served: Vec<&Value> = response["native_messages"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| &row["id"])
                    .filter(|id| sent.contains(id))
                    .collect();
                assert_eq!(served, sent, "each row stands in the answer, in its order");
            }
        }
    }

    /// A message that reaches the cap alone is its whole window. No later message is in there to keep, so the run
    /// ends on it, and the window behind its fold takes what followed.
    #[tokio::test(flavor = "current_thread")]
    async fn a_message_that_reaches_the_cap_alone_is_folded_and_the_window_goes_on_behind_it() {
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::new(ProducerState::default()), default_test_config());
        let mut long = user_row();
        // Some 21,000 tokens: over the 13,000 up to which the answers keep a message beside its summary in this window, and
        // within the 32,000 that a run is given.
        let rule = "Keep the pears dry. ".repeat(3);
        long["message"]["content"] = (0..WINDOW_CAP_BLOCKS)
            .map(|part| json!({ "type": "text", "text": format!("Rule {part} of the user. {rule}") }))
            .collect();
        let rows = [
            long,
            call_row(0, "user-row"),
            result_row(0, "The file is empty."),
        ];
        let ids_in = |response: &Value| -> Vec<Value> {
            let served = response["native_messages"].as_array().unwrap().iter();
            served
                .map(|row| row["id"].clone())
                .filter(|id| rows.iter().any(|row| row["id"] == *id))
                .collect()
        };
        let small_window = async |rows: &[Value], boundary: &Value, more_behind: bool| {
            let mut sent = request(rows, boundary);
            sent["usage"]["context_limit_tokens"] = json!(50_000);
            sent["suffix_follows"] = json!(more_behind);
            send(&handler, &store, sent).await
        };
        let first = small_window(&rows[..1], &Value::Null, true).await;
        assert_eq!(first["history_summarizer"]["fired"], true, "{first}");
        assert_eq!(ids_in(&first), ["user-row"]);
        let folded = small_window(&rows[..1], &Value::Null, true).await;
        assert_eq!(folded["boundary"]["mid"], "user-row", "{folded}");
        assert!(ids_in(&folded).is_empty(), "{folded}");

        let next = small_window(&rows, &folded["boundary"], false).await;
        assert_eq!(ids_in(&next), ["call-row-0", "result-row-0"], "{next}");
    }

    /// The next such message stands behind a fold that the window names, so this asks how a request says where it begins.
    #[tokio::test(flavor = "current_thread")]
    async fn a_second_message_that_reaches_the_cap_alone_is_folded_behind_the_first() {
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::new(ProducerState::default()), default_test_config());
        let mut long = user_row();
        long["message"]["content"] = (0..WINDOW_CAP_BLOCKS)
            .map(|part| json!({ "type": "text", "text": format!("Rule {part} of the user.") }))
            .collect();
        let mut second = long.clone();
        second["id"] = json!("second-row");
        second["parentId"] = json!("user-row");
        let rows = [long, second];
        let mut boundary = Value::Null;
        for (held, end) in [(1, "user-row"), (2, "second-row")] {
            let fires = pass_over(&handler, &store, &rows[..held], &boundary, true).await;
            assert_eq!(fires["history_summarizer"]["fired"], true, "{end}: {fires}");
            let folds = pass_over(&handler, &store, &rows[..held], &boundary, true).await;
            boundary = folds["boundary"].clone();
            assert_eq!(boundary["mid"], end, "{folds}");
        }
    }

    /// A message that is longer than what a run is given stays in the request while that fits, so none of it goes
    /// unread. At 95 percent of the limit the run reads its beginning, and the fold stands for the whole of it. One that
    /// fits stays as well once four runs over it met their time limit, since a fifth would be paid for nothing. Four that
    /// ended on an error that can be about the content say nothing of its length, so a fifth goes out.
    #[tokio::test(flavor = "current_thread")]
    async fn a_message_that_no_run_can_read_whole_is_folded_only_where_the_request_would_not_fit() {
        const LAST_RULE: &str = "The last rule of the user.";
        let chain = default_test_config().model_chain;
        // A run is given 32,000 tokens here, and half of that behind four failures.
        for (words, (failures, overruns, doubts), tokens, reads_last_rule) in [
            (60, (0, 0, 0), 60_000, None),
            (60, (0, 0, 0), 195_000, Some(false)),
            (24, (0, 0, 0), 60_000, Some(true)),
            (24, (4, 0, 0), 60_000, Some(true)),
            (24, (0, 3, 0), 60_000, Some(true)),
            (24, (0, 4, 0), 60_000, None),
            (24, (0, 4, 0), 195_000, Some(false)),
            (24, (0, 3, 1), 60_000, Some(true)),
            (24, (0, 0, 4), 60_000, Some(true)),
            (24, (0, 0, 4), 195_000, Some(false)),
        ] {
            let case = format!(
                "{words} words a part, {failures} failures, {overruns} overruns, {doubts} doubts, {tokens} tokens"
            );
            let producer = Arc::new(ProducerState::default());
            let (handler, store, _dir, _project) =
                handler_with_store(Arc::clone(&producer), default_test_config());
            let mut long = user_row();
            long["message"]["content"] = (1..WINDOW_CAP_BLOCKS)
                .map(|part| format!("Rule {part}: {}", "word ".repeat(words)))
                .chain([LAST_RULE.to_string()])
                .map(|text| json!({ "type": "text", "text": text }))
                .collect();
            let rows = [long];
            // As the newest message of the session it begins no run.
            pass(&handler, &store, &rows, &Value::Null).await;
            let loaded = store.load("ses").unwrap();
            let mut meta = loaded.meta;
            meta.history_summarizer.chunk_retry = Some(memory_store::HistorySummarizerChunkRetry {
                chunk_start: 1,
                chunk_end: 1,
                chunk_head: None,
                failures,
                overruns,
                doubts,
                held_short: None,
                model_chain_digest: history_summarizer::model_chain_digest(&chain),
                token_budget: 32_000,
            });
            store
                .commit("ses", loaded.row_version, &loaded.core, &meta)
                .unwrap();
            let mut sent = request(&rows, &Value::Null);
            sent["suffix_follows"] = json!(true);
            sent["usage"]["current_total_input_tokens"] = json!(tokens);

            let first = send(&handler, &store, sent.clone()).await;
            let second = send(&handler, &store, sent.clone()).await;
            let prompts = producer.prompts.lock().unwrap().clone();
            let read = prompts.first().map(|prompt| prompt.contains(LAST_RULE));
            assert_eq!(read, reads_last_rule, "{case}: {first}");
            if reads_last_rule.is_some() {
                assert_eq!(second["boundary"]["mid"], "user-row", "{case}: {second}");
                // The answers keep a message of up to 52,000 tokens beside its summary in this window.
                sent["boundary"] = second["boundary"].clone();
                let third = send(&handler, &store, sent).await;
                for answer in [second, third] {
                    let served = answer["native_messages"].to_string();
                    assert_eq!(served.matches(LAST_RULE).count(), 1, "{case}: {served}");
                    assert_eq!(served.matches("Rule 1:").count(), 1, "{case}");
                }
                continue;
            }
            let expected = if overruns == 4 {
                "assemble:OverrunLimit"
            } else {
                "assemble:OverBudget"
            };
            for answer in [first, second] {
                let no_fire = answer["history_summarizer"]["no_fire"].as_str();
                assert!(
                    no_fire.is_some_and(|reason| reason.starts_with(expected)),
                    "{case}: {answer}"
                );
                assert_eq!(answer["boundary"], Value::Null, "{case}");
                assert!(
                    answer["native_messages"].to_string().contains(LAST_RULE),
                    "{case}"
                );
            }
        }
    }

    /// Four runs over one message met their time limit, and then the user goes back to another branch, which has another
    /// message in its place. The session has held both. No run was made over that one, so one reads it.
    #[tokio::test(flavor = "current_thread")]
    async fn a_message_in_the_place_of_another_one_has_none_of_its_runs() {
        let chain = default_test_config().model_chain;
        for (counted, is_read) in [("user-row", false), ("other-row", true)] {
            let producer = Arc::new(ProducerState::default());
            let (handler, store, _dir, _project) =
                handler_with_store(Arc::clone(&producer), default_test_config());
            let mut long = user_row();
            long["message"]["content"] = (0..WINDOW_CAP_BLOCKS)
                .map(|part| json!({ "type": "text", "text": format!("Rule {part} of the user.") }))
                .collect();
            let mut other = long.clone();
            other["id"] = json!("other-row");
            for held in [&long, &other] {
                let rows = std::slice::from_ref(held);
                pass(&handler, &store, rows, &Value::Null).await;
            }
            for mid in ["user-row", "other-row"] {
                assert!(identity_row(&store, mid).is_some(), "{mid}");
            }
            let loaded = store.load("ses").unwrap();
            let mut meta = loaded.meta;
            let count = memory_store::HistorySummarizerChunkRetry {
                chunk_start: 1,
                chunk_end: 1,
                chunk_head: Some(counted.to_string()),
                failures: 0,
                overruns: 4,
                doubts: 0,
                held_short: None,
                model_chain_digest: history_summarizer::model_chain_digest(&chain),
                token_budget: 32_000,
            };
            meta.history_summarizer.chunk_retry = Some(count.clone());
            store
                .commit("ses", loaded.row_version, &loaded.core, &meta)
                .unwrap();

            let back = pass_over(&handler, &store, &[long], &Value::Null, true).await;
            let summarizer = &back["history_summarizer"];
            assert_eq!(summarizer["fired"] == true, is_read, "{counted}: {back}");
            assert_eq!(producer.prompts.lock().unwrap().len(), usize::from(is_read));
            let kept = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(kept.chunk_retry, (!is_read).then_some(count), "{counted}");
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_request_loop_projects_a_capped_window_and_stores_each_message_once() {
        const REQUESTS: usize = 80;
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());

        let mut rows = vec![user_row()];
        let mut boundary = Value::Null;
        let mut projected_messages = 0;
        let mut minted_tags = 0;
        let mut widest_window = 0;
        let mut widest_submitted = 0;
        let mut last_fired = false;
        let mut cap_folds = 0;
        let mut first_stored: BTreeMap<String, (String, i64)> = BTreeMap::new();
        let mut blocks_per_request = 0;
        for index in 0..REQUESTS {
            let parent = rows.last().unwrap()["id"].as_str().unwrap().to_string();
            rows.push(call_row(index, &parent));
            rows.push(result_row(
                index,
                "Validation failed: the path is required.",
            ));
            widest_submitted = widest_submitted.max(window(&rows, &boundary).len());
            let response = pass(&handler, &store, &rows, &boundary).await;
            last_fired = response["history_summarizer"]["fired"] == true;
            let timings = &response["timings"];
            let window_blocks = timings["ledger"]["window_blocks"].as_u64().unwrap() as usize;
            if index == 0 {
                blocks_per_request = window_blocks - 1;
                assert_eq!(blocks_per_request, TEXT_PARTS + 2);
            }
            projected_messages +=
                timings["projection_projected_messages"].as_u64().unwrap() as usize;
            minted_tags += timings["tag_mint_new"].as_i64().unwrap();
            widest_window = widest_window.max(window_blocks);
            if response["action"] == "HARD" && window_blocks >= WINDOW_CAP_BLOCKS {
                assert_eq!(response["materialize_reason"], "coverage_fold");
                assert_ne!(response["boundary"], boundary);
                cap_folds += 1;
            }
            boundary = response["boundary"].clone();
            for row in window(&rows, &boundary) {
                let mid = row["id"].as_str().unwrap();
                if !first_stored.contains_key(mid)
                    && let Some(stored) = identity_row(&store, mid)
                {
                    first_stored.insert(mid.to_string(), stored);
                }
            }
        }

        assert!(REQUESTS * blocks_per_request > 3 * WINDOW_CAP_BLOCKS);
        assert!(cap_folds >= 2, "{cap_folds}");
        let widest_allowed = WINDOW_CAP_BLOCKS + 2 * blocks_per_request;
        assert!(widest_window <= widest_allowed, "{widest_window}");
        let messages_per_window = 2 * widest_allowed.div_ceil(blocks_per_request);
        assert!(
            widest_submitted <= messages_per_window + 1,
            "{widest_submitted}"
        );
        assert!(
            projected_messages <= REQUESTS * messages_per_window,
            "{projected_messages}"
        );

        assert!(minted_tags >= REQUESTS as i64);
        assert_eq!(newest_tag_number(&store), minted_tags);
        let last_window: Vec<String> = window(&rows, &boundary)
            .iter()
            .map(|row| row["id"].as_str().unwrap().to_string())
            .collect();
        assert!(last_window.len() > 4);
        let settled = &last_window[1..last_window.len() - 2];
        let unchanged = |store: &MemoryStore, mids: &[String]| {
            for mid in mids {
                assert!(first_stored.contains_key(mid), "{mid}");
                assert_eq!(
                    identity_row(store, mid).as_ref(),
                    first_stored.get(mid),
                    "{mid}"
                );
            }
        };
        unchanged(&store, settled);

        assert!(!last_fired);
        for _ in 0..3 {
            let response = pass(&handler, &store, &rows, &boundary).await;
            assert_eq!(response["timings"]["tag_mint_new"], 0);
            assert_eq!(response["boundary"], boundary);
        }
        assert_eq!(newest_tag_number(&store), minted_tags);
        unchanged(&store, settled);

        let edited = REQUESTS - 2;
        let edited_mid = format!("result-row-{edited}");
        assert!(settled.contains(&edited_mid));
        let at = rows
            .iter()
            .position(|row| row["id"] == edited_mid.as_str())
            .unwrap();
        rows[at] = result_row(edited, "The file holds twelve keys.");
        let response = pass(&handler, &store, &rows, &boundary).await;
        let (identities, written) = identity_row(&store, &edited_mid).unwrap();
        let (first_identities, first_written) = &first_stored[&edited_mid];
        assert_ne!(&identities, first_identities);
        assert!(written > *first_written);
        let served = serde_json::to_string(&response["native_messages"]).unwrap();
        assert!(served.contains("The file holds twelve keys."), "{response}");
        unchanged(&store, &[format!("call-row-{edited}")]);
    }
}

/// Each round of the cancel-race tests below makes a parked history_summarizer task's cancel and
/// its blocked step ready before the task's next poll on the runtime's one thread; the task is a
/// firing or a reattach. A select that picked between them at random would take the blocked step
/// in about half the rounds, so twelve rounds show such a select in all but 1 of 4,096 runs.
const CANCEL_RACE_ROUNDS: usize = 12;

/// Cancels the session's history_summarizer firing or reattach and releases `gate` in one turn of
/// the current-thread runtime: this function has no await, so the task cannot be polled between
/// the two.
fn cancel_and_release(handler: &Handler, producer: &ProducerState, gate: &AtomicBool) {
    handler.cancel_history_summarizer_work("ses");
    gate.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
}

/// The cancel token of the session's live reattach, so a test can check that its cancel reached
/// the task it waits on. Fails when no reattach holds the session's latch.
fn live_reattach_token(handler: &Handler) -> CancellationToken {
    handler
        .reattaching_sessions
        .lock()
        .unwrap()
        .get("ses")
        .expect("a reattach holds the session's latch")
        .clone()
}

/// Waits until the session's live firing entry is gone, and fails after the wait budget.
async fn wait_for_the_cancelled_firing_to_end(handler: &Handler, round: usize) {
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    while handler
        .live_history_summarizer_sessions
        .lock()
        .unwrap()
        .contains_key("ses")
    {
        assert!(
            std::time::Instant::now() < deadline,
            "round {round}: the cancelled firing did not end"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
}

/// The fallback chain is parked on the first attempt's close when the firing is cancelled and
/// the close is released. The fallback model never starts, and the stored summarizer state is
/// the one the rejected attempt left.
#[tokio::test(flavor = "current_thread")]
async fn a_firing_polled_with_its_cancel_and_its_next_model_ready_starts_no_further_run() {
    for round in 0..CANCEL_RACE_ROUNDS {
        let producer = Arc::new(ProducerState::default());
        producer.outputs.lock().unwrap().push_back(
            history_summarizer_output(1, 10, "rejected arc").replace(
                r#"episode_type="feature""#,
                &format!(r#"episode_type="{}""#, memory_store::ARCHIVE_EPISODE_TYPE),
            ),
        );
        producer.block_close_attempt.store(true, Ordering::SeqCst);
        let config = DaemonConfig {
            model_chain: vec!["test/model".to_string(), "test/fallback".to_string()],
            ..default_test_config()
        };
        let (handler, store, _dir, _project) = handler_with_store(Arc::clone(&producer), config);
        let first = pass(&handler, &window(WINDOW_CAP_BLOCKS as u64 + 100)).await;
        assert_eq!(
            first["history_summarizer"]["reason"], "window_cap",
            "{first}"
        );
        wait_for_count(&producer.close_attempts, 1).await;
        assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
        let rejected = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(rejected.state, HistorySummarizerPhase::Idle);

        cancel_and_release(&handler, &producer, &producer.block_close_attempt);

        wait_for_the_cancelled_firing_to_end(&handler, round).await;
        assert_eq!(
            producer.starts.load(Ordering::SeqCst),
            1,
            "round {round}: a cancelled firing started the fallback model"
        );
        assert_eq!(
            store.load("ses").unwrap().meta.history_summarizer,
            rejected,
            "round {round}"
        );
    }
}

/// The producer's connect is parked, with a failure queued, when the firing is cancelled and the
/// connect is released. The connect never returns its failure, and the stored summarizer state is
/// the one the firing found.
#[tokio::test(flavor = "current_thread")]
async fn a_firing_polled_with_its_cancel_and_its_connect_ready_records_no_connect_failure() {
    for round in 0..CANCEL_RACE_ROUNDS {
        let producer = Arc::new(ProducerState::default());
        producer.connect_errors.lock().unwrap().push_back(
            HistorySummarizerProducerError::Protocol("connection refused".to_string()),
        );
        producer.block_connect.store(true, Ordering::SeqCst);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let first = pass(&handler, &window(WINDOW_CAP_BLOCKS as u64 + 100)).await;
        assert_eq!(
            first["history_summarizer"]["reason"], "window_cap",
            "{first}"
        );
        wait_for_count(&producer.connects, 1).await;
        let connecting = store.load("ses").unwrap();
        assert!(connecting.row_version.is_some());

        cancel_and_release(&handler, &producer, &producer.block_connect);

        wait_for_the_cancelled_firing_to_end(&handler, round).await;
        assert_eq!(
            producer.connect_errors.lock().unwrap().len(),
            1,
            "round {round}: a cancelled firing took its connect's result"
        );
        let after = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(
            after.counters.connect_failed, 0,
            "round {round}: a cancelled firing recorded its connect failure"
        );
        assert_eq!(after, connecting.meta.history_summarizer, "round {round}");
    }
}

/// The reattach is parked on the producer's output when the session is deleted, its work is
/// cancelled and the output is released, in that order and with no await between them, as the
/// delete path commits before it cancels. The reattach never takes the output, and no row of the
/// deleted session is written.
#[tokio::test(flavor = "current_thread")]
async fn a_reattach_polled_with_its_cancel_and_its_output_ready_writes_no_row_of_a_deleted_session()
{
    for round in 0..CANCEL_RACE_ROUNDS {
        let producer = Arc::new(ProducerState::default());
        producer
            .outputs
            .lock()
            .unwrap()
            .push_back(history_summarizer_output(1, 3, "cancelled reattach"));
        producer.block_output.store(true, Ordering::SeqCst);
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        seed_history_summarizer_phase(&store, HistorySummarizerPhase::AwaitingProducer);
        let response = call_transform(&handler, big_messages()).await;
        assert_eq!(
            response["history_summarizer"]["no_fire"], "reattaching",
            "{response}"
        );
        wait_for_count(&producer.await_outputs, 1).await;
        assert_eq!(
            store.load("ses").unwrap().meta.history_summarizer.state,
            HistorySummarizerPhase::AwaitingProducer
        );

        let token = live_reattach_token(&handler);

        store
            .delete_session("ses", project.to_str().unwrap())
            .unwrap();
        cancel_and_release(&handler, &producer, &producer.block_output);

        assert!(token.is_cancelled(), "round {round}");
        wait_for_reattach_to_finish(&handler).await;
        assert_eq!(
            producer.outputs.lock().unwrap().len(),
            1,
            "round {round}: a cancelled reattach took the producer's output"
        );
        let after = store.load("ses").unwrap();
        assert_eq!(
            after.row_version, None,
            "round {round}: a cancelled reattach wrote a row of the deleted session: {:?}",
            after.meta.history_summarizer
        );
    }
}

/// The reattach's connect is parked, with a failure queued, when its work is cancelled and the
/// connect is released. The connect never returns its failure, and the stored session is the one
/// the cancel found. Today's callers archive or delete the row before they cancel, and the failure
/// recorder would then count nothing; the test holds the cancel's own contract, that a cancelled
/// reattach takes no result of its connect.
#[tokio::test(flavor = "current_thread")]
async fn a_reattach_polled_with_its_cancel_and_its_connect_ready_records_no_connect_failure() {
    for round in 0..CANCEL_RACE_ROUNDS {
        let producer = Arc::new(ProducerState::default());
        producer.connect_errors.lock().unwrap().push_back(
            HistorySummarizerProducerError::Protocol("connection refused".to_string()),
        );
        producer.block_connect.store(true, Ordering::SeqCst);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        seed_history_summarizer_phase(&store, HistorySummarizerPhase::AwaitingProducer);
        let response = call_transform(&handler, big_messages()).await;
        assert_eq!(
            response["history_summarizer"]["no_fire"], "reattaching",
            "{response}"
        );
        wait_for_count(&producer.connects, 1).await;
        let connecting = store.load("ses").unwrap();
        let token = live_reattach_token(&handler);

        cancel_and_release(&handler, &producer, &producer.block_connect);

        assert!(token.is_cancelled(), "round {round}");
        wait_for_reattach_to_finish(&handler).await;
        assert_eq!(
            producer.connect_errors.lock().unwrap().len(),
            1,
            "round {round}: a cancelled reattach took its connect's result"
        );
        let after = store.load("ses").unwrap();
        assert_eq!(
            after.meta.history_summarizer.counters.connect_failed, 0,
            "round {round}: a cancelled reattach recorded its connect failure"
        );
        assert_eq!(after.meta, connecting.meta, "round {round}");
        assert_eq!(after.row_version, connecting.row_version, "round {round}");
    }
}

/// A reattach is spawned and not yet polled when its session is deleted, a new row of the same id
/// is stored with a firing in flight (no task runs for it), and the old reattach's work is
/// cancelled, with no await between them on the current-thread runtime. The old reattach ends at
/// its first poll: the replacement row and its version are the ones the cancel found, which
/// restart recovery would have abandoned. Each phase takes one of the two spawned arms of
/// `maybe_spawn_reattach`; neither arm connects a producer for a `Firing` row, so the connect
/// count is a side check.
#[tokio::test(flavor = "current_thread")]
async fn a_reattach_cancelled_before_its_first_poll_leaves_a_replacement_firing_untouched() {
    for (phase, spawned_label) in [
        (HistorySummarizerPhase::AwaitingProducer, "reattaching"),
        (HistorySummarizerPhase::Firing, "recovering"),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        seed_history_summarizer_phase(&store, phase.clone());
        let parsed = transform_request(big_messages(), 1, 200_000);
        let projection = wire::project_messages(&parsed.messages).unwrap();
        let binding = handler.resolve_binding(test_route(7), "ses").unwrap();
        let spawned = handler.maybe_spawn_reattach(
            Arc::clone(&store),
            &parsed,
            &binding,
            &projection,
            now_ms(),
        );
        assert_eq!(spawned, Some(spawned_label), "{phase:?}");
        let token = live_reattach_token(&handler);

        store
            .delete_session("ses", project.to_str().unwrap())
            .unwrap();
        seed_history_summarizer_phase(&store, HistorySummarizerPhase::Firing);
        let replacement = store.load("ses").unwrap();
        handler.cancel_history_summarizer_work("ses");

        assert!(token.is_cancelled(), "{phase:?}");
        wait_for_reattach_to_finish(&handler).await;
        let after = store.load("ses").unwrap();
        assert_eq!(after.meta, replacement.meta, "{phase:?}");
        assert_eq!(after.row_version, replacement.row_version, "{phase:?}");
        assert_eq!(producer.connects.load(Ordering::SeqCst), 0, "{phase:?}");
    }
}

/// A parked reattach whose session is deleted ends on its cancel alone: the producer's gate stays
/// closed and nothing wakes the task but the cancel. Once for the parked connect and once for the
/// parked output.
#[tokio::test(flavor = "current_thread")]
async fn a_parked_reattach_ends_on_its_cancel_alone() {
    for parked_on_output in [false, true] {
        let producer = Arc::new(ProducerState::default());
        let (gate, reached) = if parked_on_output {
            (&producer.block_output, &producer.await_outputs)
        } else {
            (&producer.block_connect, &producer.connects)
        };
        gate.store(true, Ordering::SeqCst);
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        seed_history_summarizer_phase(&store, HistorySummarizerPhase::AwaitingProducer);
        let response = call_transform(&handler, big_messages()).await;
        assert_eq!(
            response["history_summarizer"]["no_fire"], "reattaching",
            "{response}"
        );
        wait_for_count(reached, 1).await;
        let token = live_reattach_token(&handler);

        store
            .delete_session("ses", project.to_str().unwrap())
            .unwrap();
        handler.cancel_history_summarizer_work("ses");

        assert!(token.is_cancelled());
        wait_for_reattach_to_finish(&handler).await;
        assert!(gate.load(Ordering::SeqCst), "output: {parked_on_output}");
        assert_eq!(store.load("ses").unwrap().row_version, None);
    }
}
