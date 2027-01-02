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
        handler.bind_route(test_route(7), binding(dir.path().to_str().unwrap(), SECRET));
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

/// A descent names its session and the ones ahead of it by their keys too, and is as well formed as it was sent.
#[test]
fn a_descent_from_a_secret_session_names_each_hop_by_its_key() {
    let (key, later) = (session_key(SECRET), "ses-later");
    let mut body = request(vec![ck("m1", 1, "hello")]);
    body["lineage_switched"] = json!(true);
    body["descent_edge_id"] = json!(1);
    body["prior_conversation_key"] = json!(SECRET);
    let hops = |body: &Value| {
        let mut parsed: TransformRequest = serde_json::from_value(body.clone()).unwrap();
        parsed.key_sessions();
        parsed
            .descent_sources()
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    body["session_id"] = json!(later);
    body["constituents"] = json!([[SECRET, later, 1]]);
    assert_eq!(hops(&body), [&*key]);
    body["session_id"] = json!(SECRET);
    body["prior_conversation_key"] = json!("ses-earlier");
    body["constituents"] = json!([["ses-earlier", SECRET, 1]]);
    assert_eq!(hops(&body), ["ses-earlier"]);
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
