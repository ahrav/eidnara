//! A session whose id the secret scan detects: the daemon knows it by its key, so no cell and no log line holds the id.
use super::use_outcome_lifecycle_tests::served_handler;
use super::*;

const SECRET: &str = "password=hunter-two-9x";

fn of_the_secret(mut request: Value) -> Value {
    request["session_id"] = json!(SECRET);
    request
}

/// What stands of the session in the memory store: each table with a `session_id` that holds rows of it, and their count.
fn rows_of_the_key(store: &MemoryStore) -> Vec<(String, i64)> {
    (store
        .cells_holding_for_test(&session_key(SECRET))
        .into_iter())
    .filter_map(|(cell, rows)| Some((cell.strip_suffix(".session_id")?.to_owned(), rows)))
    .collect()
}

/// A store in which an earlier build, whose scan did not know the id's shape, ran a pass of the session and folded it: its
/// rows are those of a pass of `ses`, under the id.
async fn stored_by_an_earlier_build(data_home: &Path) {
    let producer = Arc::new(ProducerState::default());
    let store =
        Arc::new(MemoryStore::open(&dev_descriptor_at(data_home.to_str().unwrap())).unwrap());
    let handler = Handler::with_producer_factory_config_resolver(
        Arc::new(TestProducerFactory { state: producer }),
        default_test_config(),
        Arc::new(MissingSessionResolver),
    );
    handler.install_store_for_test(Arc::clone(&store));
    handler.kernel.set_expected(false);
    handler.bind_route(test_route(7), binding(data_home.to_str().unwrap(), "ses"));
    let first = call_transform(&handler, big_messages()).await;
    assert_eq!(first["history_summarizer"]["fired"], json!(true), "{first}");
    first_segment_title(&store).await;
    wait_for_idle(&store).await;
    for (cell, _) in store.cells_holding_for_test("ses") {
        if let Some(table) = cell.strip_suffix(".session_id") {
            let renamed =
                format!("UPDATE {table} SET session_id = '{SECRET}' WHERE session_id = 'ses'");
            store.execute_tag_sql_for_test(&renamed).unwrap();
        }
    }
    drop(handler);
    // The next opening needs the lease that the last holder of the store lets go of.
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    while Arc::strong_count(&store) > 1 {
        assert!(
            std::time::Instant::now() < deadline,
            "the store is still held"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
}

/// One pass and the session's commands over such a store leave the id in no cell and in no line of the log, and find what
/// stood before: the pass is counted on the stored trace, the status tells of it, and a delete takes all of it.
#[test]
fn a_pass_of_a_secret_session_writes_its_id_to_no_cell_and_no_log_line() {
    let name = stringify!(a_pass_of_a_secret_session_writes_its_id_to_no_cell_and_no_log_line);
    let log = log_of_a_child(module_path!(), name, || async {
        let dir = tempfile::tempdir().unwrap();
        stored_by_an_earlier_build(dir.path()).await;
        let (handler, store) = {
            let descriptor = dev_descriptor_at(dir.path().to_str().unwrap());
            let handler = Handler::with_producer_factory_config_resolver(
                Arc::new(TestProducerFactory {
                    state: Arc::default(),
                }),
                default_test_config(),
                Arc::new(MissingSessionResolver),
            );
            let store = Arc::new(MemoryStore::open(&descriptor).unwrap());
            handler.install_store_for_test(Arc::clone(&store));
            handler.kernel.set_expected(false);
            (handler, store)
        };
        let mut bound = binding_with_harness(dir.path().to_str().unwrap(), PI_HARNESS, SECRET);
        bound.config.memory_auto_capture = true;
        handler.bind_route(test_route(7), bound);
        let stood = rows_of_the_key(&store);
        for table in [
            "cache_state",
            "history_segments",
            "pass_trace",
            "transform_session_roots",
        ] {
            assert!(
                stood.iter().any(|(held, _)| held == table),
                "{table}: {stood:?}"
            );
        }

        let pass = call_transform_request(&handler, of_the_secret(request(big_messages()))).await;
        assert_eq!(pass["status"], "ok", "{pass}");
        let status = json!({ "method": "session.status" });
        let status = call_dispatch_request(&handler, of_the_secret(status)).await;
        assert_eq!(status["pass_trace"]["receive_count"], 2, "{status}");
        let tag = TagMintInput {
            block_id: "m1#0".to_owned(),
            kind: "message".to_owned(),
            token_count: 1,
            source_bytes: b"source".to_vec(),
        };
        let key = session_key(SECRET);
        store.seed_tags_for_test(&key, &[tag], 1).unwrap();
        for request in requests_of_the_session() {
            let named = of_the_secret(request);
            let answer = match handler.dispatch_value(test_route(7), named.clone()).await {
                PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
                answered => tool_body(answered)["ok"].to_string(),
            };
            assert_eq!(answer, "true", "{named}");
        }
        let typed = json!({ "id": "u1", "role": "user", "text": "Use port 4321 for staging." });
        let offer = json!({ "method": "memory.capture", "messages": [typed] });
        let taken = call_dispatch_request(&handler, of_the_secret(offer)).await;
        assert_eq!(taken["state"], "accepted", "{taken}");
        assert_eq!(taken["jobs"].as_array().map(Vec::len), Some(1), "{taken}");
        assert_eq!(store.cells_holding_for_test(SECRET), []);

        let deleted = call_dispatch_request(
            &handler,
            of_the_secret(json!({ "method": "session.delete" })),
        )
        .await;
        assert_eq!(deleted["ok"], json!(true), "{deleted}");
        // The mark of the delete in the capture queue is all that is left.
        assert_eq!(
            rows_of_the_key(&store),
            [("memory_capture_jobs".to_owned(), 1)]
        );
        assert_eq!(store.cells_holding_for_test(SECRET), []);
    });
    let Some(log) = log else { return };
    let timing = format!(" eidnara-pass-timing session={} ", session_key(SECRET));
    assert!(log.iter().any(|line| line.contains(&timing)), "{log:#?}");
    let named: Vec<_> = log.iter().filter(|line| line.contains(SECRET)).collect();
    assert!(named.is_empty(), "{named:#?}");
}

/// A session goes on from one of such an id, and one of such an id from another: the copy is made from the key and to it,
/// the stored state names both ends by their keys, and a repeat of the pass finds its descent done.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_from_or_to_a_secret_session_copies_by_the_keys() {
    for (source, target) in [(SECRET, "ses-later"), ("ses-earlier", SECRET)] {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::default(), default_test_config());
        for (channel, session) in [(7, target), (8, source)] {
            let bound = binding(project.to_str().unwrap(), session);
            handler.bind_route(test_route(channel), bound);
        }
        let turns = (1..=10).map(|n| ck(&format!("prior-{n}"), n, &format!("turn {n}")));
        let ahead = native_cache_request(source, turns.collect(), Vec::new());
        let ahead = serde_json::to_value(ahead).unwrap();
        let answer = call_transform_request_on_channel(&handler, 8, ahead).await;
        assert_eq!(answer["status"], "ok", "{answer}");
        let (from, to) = (session_key(source), session_key(target));
        let folded = stored_comp(1, 1, 6, "prior-6", "history one through six");
        store.append_history_segments(&from, &[folded]).unwrap();
        let epoch = store.load(&from).unwrap().meta.revert_epoch;

        let window = vec![
            lineage_summary_user(),
            wire_with_role("lineage-tail", 2, "assistant", "continued answer"),
        ];
        let mut descent = native_cache_request(target, window, Vec::new());
        descent.lineage_switched = true;
        descent.descent_edge_id = 101;
        descent.prior_conversation_key = source.to_owned();
        descent.prior_epoch = epoch;
        descent.new_epoch = epoch + 1;
        descent.constituents = vec![(source.to_owned(), target.to_owned(), epoch + 1)];
        descent.compaction_observed = true;
        let descent = serde_json::to_value(descent).unwrap();
        for disposition in ["descended", "replay"] {
            let answer = call_transform_request(&handler, descent.clone()).await;
            assert_eq!(
                answer["lineage_descent_disposition"], disposition,
                "{answer}"
            );
        }
        let meta = store.load(&to).unwrap().meta;
        assert_eq!(meta.lineage_descent_source_key.as_deref(), Some(&*from));
        assert_eq!(meta.lineage_descent_target_key, to);
        let copied = store.load_history_segments(&to).unwrap();
        assert_eq!(copied[0].end_message_id, "prior-6#0");
        assert_eq!(store.cells_holding_for_test(SECRET), []);
    }
}

/// A message that Eidnara adds to an OpenCode answer names the harness's own session, whatever the daemon knows it by. One
/// of an ordinary session has the request's id, also where the window names another.
#[test]
fn an_added_opencode_message_names_the_session_as_the_harness_does() {
    for (session, stated, named) in [
        (SECRET, SECRET, SECRET),
        ("ses", "ses", "ses"),
        ("ses", "another", "ses"),
    ] {
        let messages = vec![ck("m1", 1, "hello")];
        let mut window = opencode_native_window(&messages);
        window[0]["info"]["sessionID"] = json!(stated);
        let mut pass = native_cache_request(session, messages.clone(), window);
        pass.key_sessions();
        assert_eq!(pass.session_id, session_key(session));
        let served = vec![
            WireMessage::synthetic_user_text("summary"),
            messages[0].ck.clone(),
        ];
        let output = encode_native_pass(&pass, served, 0, &BTreeMap::new());
        assert_eq!(output[0]["info"]["sessionID"], named);
    }
}

/// Rows that the Kernel took before the scan knew the id's shape stand under the id, and no write moves them. A delete
/// of the session marks them as it did, and those under its key with them.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_of_a_secret_session_reaches_the_kernels_rows_under_its_id() {
    let (handler, _store, dir, project) = served_handler().await;
    let of = |session: &str| {
        let bound = binding(project.to_str().unwrap(), session);
        let kernel = handler.kernel.kernel_store().unwrap();
        let records = kernel.served_set(bound.kernel_project.digest(), &bound.harness, session);
        records.unwrap().unwrap_or_default()
    };
    assert_eq!(of("ses").len(), 1);
    let file = dir.path().join("kernel").join("kernel.sqlite");
    let raw = rusqlite::Connection::open(file).unwrap();
    raw.execute_batch(&format!(
        "PRAGMA foreign_keys = OFF;
         DROP TRIGGER use_outcomes_identity_immutable;
         DROP TRIGGER use_outcome_sessions_no_update;
         UPDATE use_outcome_sessions SET session_id = '{SECRET}';
         UPDATE use_outcomes SET session_id = '{SECRET}';"
    ))
    .unwrap();
    drop(raw);
    assert_eq!(of(SECRET)[0].serve.deleted_at, None);

    handler.bind_route(test_route(7), binding(project.to_str().unwrap(), SECRET));
    let deleted = call_dispatch_request(
        &handler,
        of_the_secret(json!({ "method": "session.delete" })),
    )
    .await;
    assert_eq!(deleted["ok"], json!(true), "{deleted}");
    assert!(of(SECRET)[0].serve.deleted_at.is_some());
}
