//! Native serving of the `pi` serializer profile through the typed transform handler against a
//! real store.

use super::fold_authority_handler_tests::{assert_native_state, native_config};
use super::*;

const SYNTHETIC_ID_PREFIX: &str = "eidnara:synthetic:";

fn pi_rows(messages: &[IngressMessage]) -> Vec<Value> {
    messages
        .iter()
        .map(|message| {
            let text = message_text(message);
            let pi_message = if message.ck.role == "assistant" {
                json!({
                    "role": "assistant",
                    "content": [{ "type": "text", "text": text }],
                    "usage": {},
                    "stopReason": "stop",
                    "timestamp": 1_000 + message.ordinal,
                })
            } else {
                json!({ "role": "user", "content": text, "timestamp": 1_000 + message.ordinal })
            };
            json!({ "id": message.mid, "message": pi_message })
        })
        .collect()
}

fn opencode_messages(messages: &[IngressMessage]) -> Vec<Value> {
    messages
        .iter()
        .map(|message| {
            json!({
                "info": { "id": message.mid, "sessionID": "ses", "role": message.ck.role },
                "parts": [{ "type": "text", "text": message_text(message) }],
            })
        })
        .collect()
}

fn message_text(message: &IngressMessage) -> String {
    match message.ck.content()[0].kind() {
        BlockKind::Text { text } => text.clone(),
        other => unreachable!("{other:?}"),
    }
}

fn ingress(decoded: codec::DecodedHarnessMessages) -> Vec<IngressMessage> {
    decoded
        .messages
        .into_iter()
        .map(|mut message| {
            message.ck.meta.created_at_ms = Some(1_000 + message.ordinal as i64);
            message
        })
        .collect()
}

fn alternating_transcript() -> Vec<IngressMessage> {
    big_messages()
        .into_iter()
        .map(|message| {
            if message.ordinal % 2 == 0 {
                wire_with_role(
                    &message.mid,
                    message.ordinal,
                    "assistant",
                    &message_text(&message),
                )
            } else {
                message
            }
        })
        .collect()
}

fn native_request(profile: &str, messages: Vec<IngressMessage>, native: Vec<Value>) -> Value {
    let mut request = request_with_usage(messages, 48_000, 50_000);
    request["serializer_profile"] = json!(profile);
    request["native_messages"] = json!(native);
    request
}

fn texts(profile: &str, applied: &Value) -> Vec<Vec<String>> {
    applied
        .as_array()
        .unwrap()
        .iter()
        .map(|value| {
            let parts = match profile {
                "pi" => &value["message"]["content"],
                _ => &value["parts"],
            };
            match parts {
                Value::String(text) => vec![text.clone()],
                Value::Array(parts) => parts
                    .iter()
                    .filter_map(|part| part["text"].as_str().map(str::to_owned))
                    .collect(),
                other => panic!("unexpected content {other}"),
            }
        })
        .collect()
}

fn assert_no_session_state(handler: &Handler, store: &MemoryStore) {
    assert!(!store.has_cache_state("ses").unwrap());
    assert!(
        !handler
            .transform_snapshots
            .lock()
            .unwrap()
            .entries
            .contains_key("ses")
    );
    assert!(
        !handler
            .transform_session_roots
            .lock()
            .unwrap()
            .contains_key("ses")
    );
}

fn roles(profile: &str, applied: &Value) -> Vec<String> {
    applied
        .as_array()
        .unwrap()
        .iter()
        .map(|value| {
            let role = match profile {
                "pi" => &value["message"]["role"],
                _ => &value["info"]["role"],
            };
            role.as_str().unwrap().to_owned()
        })
        .collect()
}

fn pi_ids(applied: &Value) -> Vec<String> {
    applied
        .as_array()
        .unwrap()
        .iter()
        .map(|row| codec::pi::row_id(row).unwrap().to_owned())
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_pi_window_folds_to_the_m0_m1_and_tail_an_opencode_window_gets() {
    let transcript = alternating_transcript();
    let pi_native = pi_rows(&transcript);
    let opencode_native = opencode_messages(&transcript);
    let pi_ck = ingress(
        codec::pi::decode_pi_rows(&pi_native.iter().cloned().map(Arc::new).collect::<Vec<_>>())
            .unwrap(),
    );
    let opencode_ck = ingress(codec::decode_opencode(&opencode_native));
    assert_eq!(
        pi_ck, opencode_ck,
        "equivalent transcripts decode to one CK window"
    );

    let mut applied = BTreeMap::new();
    let mut replayed = BTreeMap::new();
    for (profile, ck, native) in [
        ("pi", pi_ck, pi_native.clone()),
        ("opencode-aisdk", opencode_ck, opencode_native),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, _store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let request = native_request(profile, ck, native);
        let response = call_transform_request(&handler, request.clone()).await;
        assert_eq!(response["status"], "ok", "{profile}: {response}");
        assert_eq!(response["action"], "HARD", "{profile}: {response}");
        assert_eq!(producer.starts.load(Ordering::SeqCst), 1, "{profile}");
        applied.insert(profile, response["native_messages"].clone());
        let mut again = request;
        again["base_revision"] = json!("test-base-again");
        let response = call_transform_request(&handler, again).await;
        assert_eq!(response["status"], "ok", "{profile}: {response}");
        assert!(
            response["timings"]["native_cache_encoded_messages"]
                .as_u64()
                .is_some_and(|encoded| encoded > 0),
            "the second pass encodes its output again: {response}"
        );
        replayed.insert(profile, response["native_messages"].clone());
    }

    for outputs in [&applied, &replayed] {
        let pi = texts("pi", &outputs["pi"]);
        let opencode = texts("opencode-aisdk", &outputs["opencode-aisdk"]);
        assert!(pi[0][0].contains("autonomous summary"), "{:?}", pi[0]);
        assert_eq!(pi, opencode, "m0, m1, and tail are equal across profiles");
        assert_eq!(
            roles("pi", &outputs["pi"]),
            roles("opencode-aisdk", &outputs["opencode-aisdk"]),
        );
    }

    let ids = pi_ids(&applied["pi"]);
    let tail_start = ids
        .iter()
        .position(|id| !codec::pi::is_reserved_id(id))
        .expect("the tail survives");
    assert!(tail_start >= 1, "m0 precedes the tail: {ids:?}");
    let rows = applied["pi"].as_array().unwrap();
    for row in &rows[tail_start..] {
        let input = pi_native
            .iter()
            .find(|input| input["id"] == row["id"])
            .expect("a tail row comes from the window");
        assert_eq!(row, input);
    }

    let later: BTreeMap<String, String> = replayed["pi"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["message"].to_string(),
                row["id"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let first_m0 = &rows[0];
    assert_eq!(
        later
            .get(&first_m0["message"].to_string())
            .map(String::as_str),
        first_m0["id"].as_str(),
        "the second pass renders m0 from the same history under the same reserved id"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn identical_pi_passes_re_encode_identical_rows() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let messages = (1..=6u64)
        .map(|ordinal| {
            ck(
                &format!("{ordinal:08x}"),
                ordinal,
                &format!("turn {ordinal}"),
            )
        })
        .collect::<Vec<_>>();
    let mut request = native_request("pi", messages.clone(), pi_rows(&messages));
    request["usage"] = json!(ModuleUsage {
        current_total_input_tokens: 1_000,
        context_limit_tokens: 200_000,
        ..ModuleUsage::default()
    });
    let first = call_transform_request(&handler, request.clone()).await;
    assert_eq!(first["status"], "ok", "{first}");
    request["base_revision"] = json!("test-base-second");
    let second = call_transform_request(&handler, request).await;
    assert_eq!(second["status"], "ok", "{second}");
    assert_eq!(second["native_messages"], first["native_messages"]);
    assert!(keeps_from(&second, "previous") > 0, "{second}");
}

#[tokio::test(flavor = "current_thread")]
async fn native_serving_admits_pi_and_still_refuses_another_profile_with_no_effect() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    let messages = vec![ck("1a2b3c4d", 1, "hello")];

    for profile in ["claude-code-anthropic", "owned-llmrunner"] {
        let outcome = call_transform_outcome(
            &handler,
            native_request(profile, messages.clone(), pi_rows(&messages)),
        )
        .await;
        assert_eq!(
            error_frame(outcome),
            (
                "invalid_params".to_string(),
                format!(
                    "serializer_profile {profile} carries its window in messages, not native_messages"
                )
            )
        );
        assert_no_session_state(&handler, &store);
    }

    let rows = pi_rows(&messages);
    let response = call_transform_request(
        &handler,
        native_request("pi", messages.clone(), rows.clone()),
    )
    .await;
    assert_eq!(response["status"], "ok", "{response}");
    let applied = response["native_messages"].as_array().unwrap();
    assert_eq!(applied.last(), rows.last(), "{response}");
    assert!(
        applied[..applied.len() - 1]
            .iter()
            .all(|row| codec::pi::is_reserved_id(codec::pi::row_id(row).unwrap())),
        "{response}"
    );
}

/// One row of every closed Pi role, led by the summary row Pi's own compaction writes, with the
/// tool call and its result paired.
fn every_closed_role_rows() -> Vec<Value> {
    vec![
        json!({ "id": "eidnara:compactionSummary:c0ffee00", "message": {
            "role": "compactionSummary", "summary": "earlier", "tokensBefore": 10, "timestamp": 1
        } }),
        json!({ "id": "eidnara:branchSummary:c0ffee01", "message": {
            "role": "branchSummary", "summary": "branch", "fromId": "1a2b3c4d", "timestamp": 2
        } }),
        json!({ "id": "1a2b3c4d", "message": {
            "role": "user", "content": [{ "type": "text", "text": "run it" }], "timestamp": 3
        } }),
        json!({ "id": "2b3c4d5e", "message": {
            "role": "assistant",
            "content": [{
                "type": "toolCall", "id": "call-1", "name": "bash", "arguments": { "command": "ls" }
            }],
            "usage": {}, "stopReason": "toolUse", "timestamp": 4
        } }),
        json!({ "id": "3c4d5e6f", "message": {
            "role": "toolResult", "toolCallId": "call-1", "toolName": "bash",
            "content": [{ "type": "text", "text": "a b" }], "isError": false, "timestamp": 5
        } }),
        json!({ "id": "4d5e6f70", "message": {
            "role": "bashExecution", "command": "pwd", "output": "/w", "exitCode": 0,
            "cancelled": false, "truncated": false, "timestamp": 6
        } }),
        json!({ "id": "eidnara:custom:5e6f7081", "message": {
            "role": "custom", "customType": "note", "content": "custom", "display": true,
            "timestamp": 7
        } }),
    ]
}

#[tokio::test(flavor = "current_thread")]
async fn every_closed_role_serves_through_the_handler_and_replays_its_row() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, _project) = handler_with_store(producer, default_test_config());
    let rows = every_closed_role_rows();
    let shared: Vec<Arc<Value>> = rows.iter().cloned().map(Arc::new).collect();
    let ck = ingress(codec::pi::decode_pi_rows(&shared).unwrap());
    let mut request = native_request("pi", ck, rows.clone());
    request["usage"] = json!(ModuleUsage {
        current_total_input_tokens: 1_000,
        context_limit_tokens: 200_000,
        ..ModuleUsage::default()
    });
    let response = call_transform_request(&handler, request).await;
    assert_eq!(response["status"], "ok", "{response}");
    let replayed: Vec<&Value> = response["native_messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| rows.iter().any(|input| input["id"] == row["id"]))
        .collect();
    assert_eq!(replayed, rows.iter().collect::<Vec<_>>(), "{response}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_first_pi_window_with_an_unknown_role_leaves_no_session_state() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    let messages = vec![ck("1a2b3c4d", 1, "hello")];
    let mut rows = pi_rows(&messages);
    rows[0]["message"]["role"] = json!("systemNotice");
    let outcome = call_transform_outcome(&handler, native_request("pi", messages, rows)).await;
    assert_eq!(error_code(outcome), "invalid_params");
    assert_no_session_state(&handler, &store);
}

#[tokio::test(flavor = "current_thread")]
async fn a_pi_window_with_an_unknown_role_declines_with_no_state_change() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    let messages = vec![ck("1a2b3c4d", 1, "hello"), ck("2b3c4d5e", 2, "again")];
    let first = call_transform_request(
        &handler,
        native_request("pi", messages.clone(), pi_rows(&messages)),
    )
    .await;
    assert_eq!(first["status"], "ok", "{first}");
    let before = store.load("ses").unwrap();

    let mut unknown = pi_rows(&messages);
    unknown[1]["message"]["role"] = json!("systemNotice");
    let mut reserved = pi_rows(&messages);
    reserved[0]["id"] = json!("eidnara:user:1a2b3c4d");
    let mut malformed = pi_rows(&messages);
    malformed[1]["message"] = json!("assistant");
    for (window, rows, expected) in [
        (messages.clone(), unknown, "\"systemNotice\""),
        (messages.clone(), reserved, "must carry a host entry id"),
        (
            messages.clone(),
            malformed,
            "is not an {id, message: {role}} row",
        ),
    ] {
        let outcome = call_transform_outcome(&handler, native_request("pi", window, rows)).await;
        let (code, message) = error_frame(outcome);
        assert_eq!(code, "invalid_params");
        assert!(message.contains(expected), "{message}");
    }

    let after = store.load("ses").unwrap();
    assert_eq!(after.row_version, before.row_version);
    assert!(after.meta == before.meta);
}

#[tokio::test(flavor = "current_thread")]
async fn tagging_applies_to_a_pi_window() {
    assert!(tagging_surface_active(Some(SerializerProfile::Pi), true));
    assert!(!tagging_surface_active(Some(SerializerProfile::Pi), false));

    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, _project) = handler_with_store(producer, default_test_config());
    let messages = (1..=25u64)
        .map(|ordinal| {
            ck(
                &format!("{ordinal:08x}"),
                ordinal,
                &format!("output {ordinal}"),
            )
        })
        .collect::<Vec<_>>();
    let mut request = native_request("pi", messages.clone(), pi_rows(&messages));
    request["usage"] = json!(ModuleUsage {
        current_total_input_tokens: 45_000,
        context_limit_tokens: 50_000,
        ..ModuleUsage::default()
    });
    request["tool_present"] = json!(true);

    let transition = call_transform_request(&handler, request.clone()).await;
    assert_eq!(transition["surface_state"], "transition", "{transition}");
    let tagged = call_transform_request(&handler, request).await;
    assert_eq!(tagged["surface_state"], "active", "{tagged}");
    let rows = tagged["native_messages"].as_array().unwrap();
    let first_host = rows
        .iter()
        .find(|row| row["id"] == "00000001")
        .expect("the first host message is served");
    assert_eq!(first_host["message"]["content"], "§1§ output 1");
    assert_eq!(first_host["message"]["role"], "user");
}

#[test]
fn a_user_hint_in_string_content_counts_as_carried() {
    let outcome = transform::UserHintOutcome {
        block_id: "00000001#0".to_string(),
        hint_text: "remembered hint".to_string(),
        trace: transform::UserHintTrace::default(),
        deferred: false,
        applied: true,
        attached: false,
    };
    let carried = [Arc::new(json!({
        "id": "00000001",
        "message": { "role": "user", "content": "question\n\nremembered hint", "timestamp": 1 }
    }))];
    assert!(native_carries_user_hint(
        Some(SerializerProfile::Pi),
        &carried,
        &outcome
    ));
    let absent = [Arc::new(json!({
        "id": "00000001",
        "message": { "role": "user", "content": "question", "timestamp": 1 }
    }))];
    assert!(!native_carries_user_hint(
        Some(SerializerProfile::Pi),
        &absent,
        &outcome
    ));
}

/// A native binding that keeps the summarizer chain and withdraws fold authority through
/// `compaction.enabled`, so a native pass has a chain it could fire.
fn native_config_with_a_live_chain() -> DaemonConfig {
    let config = DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    };
    assert!(!config.model_chain.is_empty() && !config.eidnara_folds());
    config
}

/// A handler over a real store and an open kernel whose route binds `config` for the session's
/// project, with the project's scope object in place for canonical memory rows.
async fn pi_handler(
    producer: &Arc<ProducerState>,
    config: DaemonConfig,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, SessionBinding) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(producer), default_test_config()).await;
    let bound = bind_project(&handler, &project, 7, config);
    (handler, store, dir, bound)
}

/// Binds route `channel` to session `ses` in the project at `root` under `config`, with the
/// project's scope object in place for canonical memory rows.
fn bind_project(
    handler: &Handler,
    root: &std::path::Path,
    channel: u16,
    config: DaemonConfig,
) -> SessionBinding {
    let mut bound = binding(root.to_str().unwrap(), "ses");
    bound.config = config;
    let kernel = handler.kernel.kernel_store().unwrap();
    ensure_project_scope(&kernel, &bound, &format!("project-scope-{channel}"));
    handler.bind_route(test_route(channel), bound.clone());
    bound
}

/// Commits, under operation `key`, the scope object canonical memory rows of `bound`'s project
/// name.
fn ensure_project_scope(kernel: &kernel::KernelStore, bound: &SessionBinding, key: &str) {
    kernel
        .commit(kernel_route_fixtures::intent(key), |envelope| {
            let mut domains = HashSet::new();
            let mut ready = false;
            let mut refused = None;
            kernel_routes::commit::ensure_scope(
                envelope,
                &bound.kernel_project,
                &mut ready,
                &mut domains,
                &mut refused,
            )?;
            Ok(String::new())
        })
        .unwrap();
}

/// The closed-role rows followed by a long transcript that an Eidnara binding folds at high
/// pressure.
fn long_window() -> Vec<Value> {
    let mut rows = every_closed_role_rows();
    rows.extend(pi_rows(&alternating_transcript()));
    rows
}

/// A Pi pass over `rows` at the stated pressure. The test client names every attempt with a fresh
/// base revision, offers its retained output as `previous`, and applies the response's recipe.
async fn serve(
    handler: &Handler,
    rows: &[Value],
    current_total_input_tokens: u64,
    context_limit_tokens: u64,
) -> Value {
    let usage = (current_total_input_tokens, context_limit_tokens);
    serve_on(handler, 7, rows, usage).await
}

/// [`serve`] on route `channel`.
async fn serve_on(handler: &Handler, channel: u16, rows: &[Value], usage: (u64, u64)) -> Value {
    let (current_total_input_tokens, context_limit_tokens) = usage;
    let shared: Vec<Arc<Value>> = rows.iter().cloned().map(Arc::new).collect();
    let ck = ingress(codec::pi::decode_pi_rows(&shared).unwrap());
    let mut request = native_request("pi", ck, rows.to_vec());
    request["usage"] = json!(ModuleUsage {
        current_total_input_tokens,
        context_limit_tokens,
        ..ModuleUsage::default()
    });
    request.as_object_mut().unwrap().remove("base_revision");
    let response = call_transform_request_on_channel(handler, channel, request).await;
    assert_eq!(response["status"], "ok", "{response}");
    response
}

/// The texts of the two synthetic rows that lead an additive Pi output: m0, then m1.
fn synthetic_texts(applied: &Value) -> Vec<String> {
    let lead = json!(applied.as_array().unwrap()[..2]);
    assert!(
        pi_ids(&lead)
            .iter()
            .all(|id| id.starts_with(SYNTHETIC_ID_PREFIX)),
        "{lead}"
    );
    texts("pi", &lead)
        .into_iter()
        .map(|text| text.concat())
        .collect()
}

/// Asserts the additive shape: two synthetic user rows, then exactly the submitted rows in order.
fn assert_additive_shape(response: &Value, rows: &[Value], context: &str) {
    let applied = response["native_messages"].as_array().unwrap();
    assert_eq!(applied.len(), rows.len() + 2, "{context}: {response}");
    let ids = pi_ids(&response["native_messages"]);
    assert!(
        ids[..2]
            .iter()
            .all(|id| id.starts_with(SYNTHETIC_ID_PREFIX)),
        "{context}: {ids:?}"
    );
    assert_eq!(
        roles("pi", &response["native_messages"])[..2],
        ["user", "user"],
        "{context}"
    );
    assert_eq!(&applied[2..], rows, "{context}");
}

/// Asserts a recipe that inserts m0 and m1 and then keeps every submitted row from the input by
/// position, so the client serves the values it submitted.
fn assert_inserts_then_input_keep(response: &Value, rows: &[Value], context: &str) {
    let operations = response["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 2, "{context}: {response}");
    assert_eq!(operations[0]["op"], "insert", "{context}");
    assert_eq!(
        operations[0]["values"].as_array().unwrap().len(),
        2,
        "{context}"
    );
    assert_eq!(
        operations[1],
        json!({ "op": "keep", "source": "input", "start": 0, "count": rows.len() }),
        "{context}"
    );
}

/// Asserts a recipe that serves the whole retained output, m0 and m1 included, as one keep.
fn assert_whole_previous_keep(response: &Value, rows: &[Value], context: &str) {
    assert_eq!(
        response["operations"],
        json!([{ "op": "keep", "source": "previous", "start": 0, "count": rows.len() + 2 }]),
        "{context}: {response}"
    );
}

/// Asserts the additive-only state a committed native pass leaves, with the ingress scalars of the
/// pass over `rows` at `usage`.
fn assert_native_commit(store: &MemoryStore, rows: &[Value], usage: (u64, u64), context: &str) {
    assert_native_state(store, "ses", context);
    let meta = store.load("ses").unwrap().meta;
    let last_usage = meta.last_usage.expect("the pass records its usage");
    assert_eq!(
        (
            last_usage.current_total_input_tokens,
            last_usage.context_limit_tokens
        ),
        usage,
        "{context}"
    );
    let shared: Vec<Arc<Value>> = rows.iter().cloned().map(Arc::new).collect();
    let decoded = codec::pi::decode_pi_rows(&shared).unwrap();
    let newest = decoded.messages.last().unwrap();
    let last_id = rows.last().unwrap()["id"].as_str().unwrap();
    assert_eq!(newest.mid, last_id, "{context}");
    let blocks = newest.ck.content().len();
    let newest_block = format!(
        "{last_id}#{}",
        blocks.checked_sub(1).expect("the row has a block")
    );
    assert_eq!(
        meta.newest_live_block_id.as_deref(),
        Some(newest_block.as_str()),
        "{context}"
    );
    assert_eq!(meta.newest_live_ordinal, newest.ordinal, "{context}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_native_pi_pass_serves_m0_m1_then_every_row_and_starts_no_summarizer() {
    let mut pressured = false;
    // The pressured arm serves the long window, which an Eidnara binding folds at the same
    // pressure (`the_same_pi_windows_differ_by_binding_alone`), so its chain has work it could do.
    for (arm, config, rows, input_tokens, limit_tokens) in [
        (
            "empty chain",
            native_config(),
            every_closed_role_rows(),
            1_000,
            200_000,
        ),
        (
            "live chain",
            native_config_with_a_live_chain(),
            every_closed_role_rows(),
            1_000,
            200_000,
        ),
        (
            "live chain at 96%",
            native_config_with_a_live_chain(),
            long_window(),
            48_000,
            50_000,
        ),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, _bound) = pi_handler(&producer, config).await;

        let response = serve(&handler, &rows, input_tokens, limit_tokens).await;

        assert_eq!(response["boundary"], Value::Null, "{arm}: {response}");
        assert_eq!(response["action"], "HARD", "{arm}: {response}");
        assert_eq!(response["materialize_reason"], "first_render", "{arm}");
        assert_inserts_then_input_keep(&response, &rows, arm);
        assert_additive_shape(&response, &rows, arm);
        assert_eq!(
            pi_ids(&response["native_messages"])[2],
            "eidnara:compactionSummary:c0ffee00",
            "{arm}: the host's own summary leads the served window"
        );
        let diagnostics = &response["history_summarizer"];
        assert_eq!(diagnostics["fired"], false, "{arm}: {diagnostics}");
        assert_eq!(diagnostics["no_fire"], "native_authority", "{arm}");
        let timings = &response["timings"];
        assert_eq!(timings["trigger_tokenized_blocks"], 0, "{arm}: {timings}");
        assert_eq!(timings["trigger_eval"], 0.0, "{arm}: {timings}");
        assert_eq!(response["committed"], true, "{arm}: {response}");
        assert_native_commit(&store, &rows, (input_tokens, limit_tokens), arm);
        pressured |= input_tokens * 100 >= limit_tokens * 95;
        assert_eq!(producer.starts.load(Ordering::SeqCst), 0, "{arm}");
        assert_eq!(producer.connects.load(Ordering::SeqCst), 0, "{arm}");
    }
    assert!(pressured, "one arm runs at or above 95 percent pressure");
}

#[tokio::test(flavor = "current_thread")]
async fn the_same_pi_windows_differ_by_binding_alone() {
    let closed_roles = every_closed_role_rows();
    let long = long_window();
    let mut outcomes = BTreeMap::new();
    for (authority, config, folds) in [
        ("eidnara", default_test_config(), true),
        ("native", native_config_with_a_live_chain(), false),
    ] {
        for (window, rows) in [("closed roles", &closed_roles), ("long", &long)] {
            let producer = Arc::new(ProducerState::default());
            let (handler, store, _dir, _bound) = pi_handler(&producer, config.clone()).await;
            let response = serve(&handler, rows, 48_000, 50_000).await;
            assert_eq!(
                store.load("ses").unwrap().meta.eidnara_folds,
                Some(folds),
                "{authority} {window}"
            );
            let producer_calls = (
                producer.starts.load(Ordering::SeqCst),
                producer.connects.load(Ordering::SeqCst),
            );
            outcomes.insert((authority, window), (response, producer_calls));
        }
    }

    // The closed-role window is too short to fold: both authorities serve it whole, and only the
    // Eidnara binding evaluates the fold trigger.
    let (eidnara, eidnara_calls) = &outcomes[&("eidnara", "closed roles")];
    let (native, native_calls) = &outcomes[&("native", "closed roles")];
    assert_eq!(eidnara["native_messages"], native["native_messages"]);
    assert_additive_shape(native, &closed_roles, "native closed roles");
    assert_eq!(
        eidnara["history_summarizer"]["no_fire"], "trigger_false",
        "{eidnara}"
    );
    assert!(
        eidnara["timings"]["trigger_tokenized_blocks"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(
        native["history_summarizer"]["no_fire"], "native_authority",
        "{native}"
    );
    assert_eq!(native["timings"]["trigger_tokenized_blocks"], 0, "{native}");
    assert_eq!((*eidnara_calls, *native_calls), ((0, 0), (0, 0)));

    // The long window at 96 percent folds under Eidnara, as the folding Pi case above records, and
    // is served whole under native authority with no producer call.
    let (eidnara, (eidnara_starts, _)) = &outcomes[&("eidnara", "long")];
    let (native, native_calls) = &outcomes[&("native", "long")];
    assert_eq!(*eidnara_starts, 1, "{eidnara}");
    assert!(
        synthetic_texts(&eidnara["native_messages"])[0].contains("autonomous summary"),
        "{eidnara}"
    );
    assert!(eidnara["native_messages"].as_array().unwrap().len() < long.len() + 2);
    assert_eq!(*native_calls, (0, 0), "{native}");
    assert_eq!(
        native["history_summarizer"]["no_fire"], "native_authority",
        "{native}"
    );
    assert_inserts_then_input_keep(native, &long, "native long window");
    assert_additive_shape(native, &long, "native long window");
}

#[tokio::test(flavor = "current_thread")]
async fn a_repeated_native_pi_window_reconstructs_identical_rows() {
    let rows = every_closed_role_rows();
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _bound) =
        pi_handler(&producer, native_config_with_a_live_chain()).await;
    let first = serve(&handler, &rows, 1_000, 200_000).await;
    assert_eq!(first["committed"], true, "{first}");
    assert_inserts_then_input_keep(&first, &rows, "first pass");
    assert_additive_shape(&first, &rows, "first pass");
    assert_native_commit(&store, &rows, (1_000, 200_000), "first pass");

    let mut revisions = vec![first["output_revision"].clone()];
    // `committed` is expected false only where the repeat leaves metadata unchanged; a new usage
    // reading is metadata a repeat still commits.
    for (arm, input_tokens, retained, committed) in [
        ("unchanged", 1_000, true, Some(false)),
        ("again", 1_000, true, Some(false)),
        ("new usage", 2_000, true, Some(true)),
        ("retention lost", 2_000, false, None),
    ] {
        if !retained {
            let mut clients = handler.test_client.lock().unwrap();
            clients.get_mut("ses").unwrap().applied_native = None;
        }
        let before = store.load("ses").unwrap();
        let repeat = serve(&handler, &rows, input_tokens, 200_000).await;
        let after = store.load("ses").unwrap();

        assert_eq!(
            serde_json::to_string(&repeat["native_messages"]).unwrap(),
            serde_json::to_string(&first["native_messages"]).unwrap(),
            "{arm}"
        );
        assert!(
            !revisions.contains(&repeat["output_revision"]),
            "{arm}: a fresh output revision: {repeat}"
        );
        if retained {
            assert_eq!(
                repeat["previous_output_revision"],
                revisions[revisions.len() - 1],
                "{arm}"
            );
            assert_whole_previous_keep(&repeat, &rows, arm);
        } else {
            assert_eq!(keeps_from(&repeat, "previous"), 0, "{arm}: {repeat}");
            assert_inserts_then_input_keep(&repeat, &rows, arm);
        }
        revisions.push(repeat["output_revision"].clone());
        let metadata_changed = after.meta != before.meta || after.row_version != before.row_version;
        assert_eq!(
            repeat["committed"] == true,
            metadata_changed,
            "{arm}: {repeat}"
        );
        if let Some(committed) = committed {
            assert_eq!(repeat["committed"], committed, "{arm}: {repeat}");
        }
        assert_native_commit(&store, &rows, (input_tokens, 200_000), arm);
    }
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
    assert_eq!(producer.connects.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "current_thread")]
async fn a_canonical_memory_write_keeps_native_pi_m0_and_a_retirement_or_hide_rebuilds_it() {
    let rows = every_closed_role_rows();
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, bound) =
        pi_handler(&producer, native_config_with_a_live_chain()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let write = |key: &str, id: &str, summary: &str| {
        kernel_route_fixtures::commit_verified_memory(
            &kernel,
            key,
            id,
            &bound.kernel_project.scope_id(),
            "PROJECT_RULES",
            summary,
        )
    };
    let change =
        |key: &str, edit: &dyn Fn(&mut kernel::Envelope<'_>) -> Result<(), kernel::KernelError>| {
            let intent = kernel_route_fixtures::intent(key);
            kernel
                .commit(intent, |envelope| edit(envelope).map(|()| String::new()))
                .unwrap();
        };
    write("native-rule", "mem-native", "Serve the window additively.");
    let native = "mem-native: Serve the window additively.";
    let first = serve(&handler, &rows, 1_000, 200_000).await;
    assert_eq!(first["materialize_reason"], "first_render", "{first}");
    assert!(
        synthetic_texts(&first["native_messages"])[0].contains(native),
        "{first}"
    );
    assert_native_commit(&store, &rows, (1_000, 200_000), "first pass");
    let before = store.load("ses").unwrap().meta;

    // A later write keeps m0 and every row as served, and the pass that holds the epoch says so
    // and leaves no m1 delta pending.
    write(
        "native-later",
        "mem-later",
        "Keep m0 across a memory epoch.",
    );
    let line = "mem-later: Keep m0 across a memory epoch.";
    let held = serve(&handler, &rows, 1_000, 200_000).await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_whole_previous_keep(&held, &rows, "the held epoch");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    let status = json!({ "method": "session.status", "session_id": "ses" });
    let status = call_dispatch_request_on_channel(&handler, 7, status).await;
    assert_eq!(status["pending_m1_delta"], false, "{status}");
    assert_native_commit(&store, &rows, (1_000, 200_000), "the held epoch");

    // Retiring a row m0 was composed from rebuilds m0 from the current memory.
    change("retire-native", &|envelope| {
        envelope.retire_decision("mem-native").map(drop)
    });
    let second = serve(&handler, &rows, 1_000, 200_000).await;

    assert_eq!(second["action"], "HARD", "{second}");
    assert_eq!(
        second["materialize_reason"], "project_memory_epoch",
        "{second}"
    );
    // Only m0 is rebuilt: the recipe inserts it and keeps m1 and every submitted row from the
    // retained output.
    let operations = second["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 2, "{second}");
    assert_eq!(operations[0]["op"], "insert", "{second}");
    assert_eq!(
        operations[0]["values"].as_array().unwrap().len(),
        1,
        "{second}"
    );
    assert_eq!(
        operations[1],
        json!({ "op": "keep", "source": "previous", "start": 1, "count": rows.len() + 1 }),
        "{second}"
    );
    assert_additive_shape(&second, &rows, "after the memory write");
    let synthetic = synthetic_texts(&second["native_messages"]);
    assert_eq!(
        synthetic[0].matches("<project-memory>").count(),
        1,
        "{synthetic:?}"
    );
    assert_eq!(synthetic[0].matches(line).count(), 1, "{synthetic:?}");
    assert!(!synthetic[0].contains(native), "{synthetic:?}");
    // The additive composition ends the block with the closing sentence, once.
    let note = memory_render::PROJECT_MEMORY_NOTE;
    assert_eq!(synthetic[0].matches(note).count(), 1, "{synthetic:?}");
    let opened = synthetic[0].find("<project-memory>").unwrap();
    let closed = synthetic[0][opened..].find("</project-memory>").unwrap() + opened;
    assert!(
        synthetic[0][opened..closed].ends_with(&format!("\n{line}\n</PROJECT_RULES>\n{note}\n")),
        "the block's first closing tag follows the note: {synthetic:?}"
    );
    let served = serde_json::to_string(&second["native_messages"]).unwrap();
    assert_eq!(
        served.matches(line).count(),
        1,
        "one copy per request: {served}"
    );
    assert_ne!(
        second["project_memory"], first["project_memory"],
        "{second}"
    );
    let after = store.load("ses").unwrap().meta;
    // The kernel write reaches the pass through the rendered-row revision, and the pass leaves no
    // project-memory epoch pending.
    assert_ne!(after.m1_external_revision, before.m1_external_revision);
    assert!(!before.project_memory_epoch_pending);
    assert!(!after.project_memory_epoch_pending);
    assert_native_commit(&store, &rows, (1_000, 200_000), "memory HARD");

    // A state-sync epoch bump marks the project-memory epoch pending; the next pass holds m0 with
    // the same memory and clears the flag.
    // The complete seed carries no history segments; it only advances the epoch.
    let mut sync = seed_batch(0, 1, 0, 0);
    sync["project_memory_epoch"] = json!(7);
    let synced = handler.dispatch_value(test_route(7), sync).await;
    assert!(matches!(synced, PreparedOutcome::Response(_)), "{synced:?}");
    assert!(store.load("ses").unwrap().meta.project_memory_epoch_pending);

    let epoch = serve(&handler, &rows, 1_000, 200_000).await;

    assert_eq!(epoch["action"], "SOFT+", "{epoch}");
    assert_eq!(epoch["project_memory_epoch"], "held", "{epoch}");
    assert_eq!(
        epoch["native_messages"], second["native_messages"],
        "{epoch}"
    );
    assert!(!store.load("ses").unwrap().meta.project_memory_epoch_pending);
    assert_native_commit(&store, &rows, (1_000, 200_000), "held epoch");

    let third = serve(&handler, &rows, 1_000, 200_000).await;
    assert_eq!(third["action"], "SOFT+", "{third}");
    assert_eq!(third["committed"], false, "{third}");
    assert_whole_previous_keep(&third, &rows, "after the memory HARD");
    assert_eq!(
        third["native_messages"], second["native_messages"],
        "{third}"
    );
    assert_native_commit(&store, &rows, (1_000, 200_000), "after the memory HARD");

    // A disposition that hides a row m0 was composed from rebuilds it as well.
    change("hide-later", &|envelope| {
        let classes = (
            kernel::SourceClass::TrustedLocalCode,
            kernel::TaintClass::CurrentCode,
        );
        let quarantine = kernel::EventKind::Quarantine;
        let hide = kernel_route_fixtures::admission("mem-later", quarantine, None, classes);
        envelope.record_admission(hide).map(drop)
    });
    let hidden = serve(&handler, &rows, 1_000, 200_000).await;
    assert_eq!(
        hidden["materialize_reason"], "project_memory_epoch",
        "{hidden}"
    );
    let m0 = &synthetic_texts(&hidden["native_messages"])[0];
    assert!(!m0.contains(line) && !m0.contains(native), "{m0}");
    assert_native_commit(&store, &rows, (1_000, 200_000), "the hide HARD");
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
    assert_eq!(producer.connects.load(Ordering::SeqCst), 0);
}

/// A native Pi session over a real kernel whose project holds the rows `write` commits.
struct NativeMemory {
    handler: Handler,
    store: Arc<MemoryStore>,
    _dir: tempfile::TempDir,
    bound: SessionBinding,
    kernel: Arc<kernel::KernelStore>,
    rows: Vec<Value>,
}

impl NativeMemory {
    async fn new(config: DaemonConfig) -> Self {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, dir, bound) = pi_handler(&producer, config).await;
        let kernel = handler.kernel.kernel_store().unwrap();
        Self {
            handler,
            store,
            _dir: dir,
            bound,
            kernel,
            rows: every_closed_role_rows(),
        }
    }

    fn write(&self, id: &str, summary: &str) {
        let scope = self.bound.kernel_project.scope_id();
        kernel_route_fixtures::commit_verified_memory(
            &self.kernel,
            &format!("write-{id}"),
            id,
            &scope,
            "PROJECT_RULES",
            summary,
        );
    }

    fn change(
        &self,
        key: &str,
        edit: impl Fn(&mut kernel::Envelope<'_>) -> Result<(), kernel::KernelError>,
    ) {
        self.kernel
            .commit(kernel_route_fixtures::intent(key), |envelope| {
                edit(envelope).map(|()| String::new())
            })
            .unwrap();
    }

    async fn pass(&self) -> Value {
        serve(&self.handler, &self.rows, 1_000, 200_000).await
    }

    async fn m0(&self) -> (Value, String) {
        let response = self.pass().await;
        let m0 = synthetic_texts(&response["native_messages"])[0].clone();
        (response, m0)
    }
}

/// Admits decision `id` as current code on an observation of its own source kind, lineage and
/// revision.
fn verify_on(
    envelope: &mut kernel::Envelope<'_>,
    id: &str,
    (source_kind, source_id, source_revision): (&str, &str, i64),
) -> Result<(), kernel::KernelError> {
    let observation = format!("{id}-observed");
    envelope.insert_observation(kernel::ObservationSpec {
        observation_id: observation.clone(),
        object_id: observation.clone(),
        domain_id: kernel_route_fixtures::MEMORY_DOMAIN.to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        observation_kind: "code_present".to_string(),
        payload: kernel::ObservationPayload {
            summary: "code present".to_string(),
            classification: "code_present".to_string(),
            detail: None,
        },
        observed_at: 1,
        dependencies: Vec::new(),
        source_kind: source_kind.to_string(),
        source_id: source_id.to_string(),
        source_revision,
        sensitivity: kernel::Sensitivity::Normal,
    })?;
    let classes = (
        kernel::SourceClass::TrustedLocalCode,
        kernel::TaintClass::CurrentCode,
    );
    let event = kernel::EventKind::CodeObserved;
    let verified = kernel_route_fixtures::admission(id, event, Some(&observation), classes);
    envelope.record_admission(verified).map(drop)
}

fn successor(
    session: &NativeMemory,
    id: &str,
    lineage: &str,
    revision: i64,
) -> kernel::DecisionSpec {
    let scope = session.bound.kernel_project.scope_id();
    let mut spec =
        kernel_route_fixtures::memory_decision_spec(id, &scope, "PROJECT_RULES", "Successor rule.");
    spec.source_id = lineage.to_string();
    spec.source_revision = revision;
    spec
}

#[tokio::test(flavor = "current_thread")]
async fn a_correction_rebuilds_native_pi_m0_with_its_successor() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    s.write("mem-old", "Old rule.");
    let (first, m0) = s.m0().await;
    assert!(m0.contains("mem-old: Old rule."), "{first}");

    // The correction's successor is shown, and m0 is rebuilt to show it.
    s.change("replace-old", |envelope| {
        envelope.supersede_decision("mem-old", successor(&s, "mem-new", "mem-old-lineage", 2))?;
        verify_on(envelope, "mem-new", ("repo", "mem-old-lineage", 2))
    });
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(!m0.contains("Old rule."), "{m0}");
    assert!(m0.contains("mem-new: Successor rule."), "{m0}");
    assert_native_commit(&s.store, &s.rows, (1_000, 200_000), "the correction HARD");
}

#[tokio::test(flavor = "current_thread")]
async fn a_fact_a_held_block_displaced_still_rebuilds_native_pi_m0_when_it_is_retired() {
    let config = DaemonConfig {
        memory_budget_tokens: 500.0,
        ..native_config_with_a_live_chain()
    };
    let s = NativeMemory::new(config).await;
    // Each rule takes most of the budget, so the block holds the newest one and the line that
    // names what it leaves out.
    let rule = |name: &str| {
        format!(
            "{name} rule: {}",
            "keep the block within its budget ".repeat(40)
        )
    };
    s.write("mem-kept-out", &rule("Oldest"));
    s.write("mem-displaced", &rule("Displaced"));
    let (first, m0) = s.m0().await;
    assert!(m0.contains("mem-displaced: Displaced rule"), "{first}");
    assert!(!m0.contains("mem-kept-out:"), "{first}");
    s.write("mem-newest", &rule("Newest"));
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");

    // Retiring the fact the held m0 serves leaves the current block as it was.
    s.change("retire-displaced", |envelope| {
        envelope.retire_decision("mem-displaced").map(drop)
    });
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(!m0.contains("Displaced rule"), "{m0}");
    assert!(m0.contains("mem-newest: Newest rule"), "{m0}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_withdrawn_contest_rebuilds_the_native_pi_m0_that_quotes_it() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let scope = s.bound.kernel_project.scope_id();
    let report = "Assistant reported: the limit is 500.";
    s.change("contest", |envelope| {
        kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
        // The report is labeled: quotable on explicit search and not in the block of its own.
        let spec = kernel_route_fixtures::memory_decision_spec(
            "mem-report",
            &scope,
            "PROJECT_RULES",
            report,
        );
        envelope.insert_decision(spec)?;
        kernel_route_fixtures::verify_decision(envelope, "mem-report")?;
        let classes = (
            kernel::SourceClass::TrustedLocalCode,
            kernel::TaintClass::CurrentCode,
        );
        let stale = kernel_route_fixtures::admission(
            "mem-report",
            kernel::EventKind::MarkStale,
            None,
            classes,
        );
        envelope.record_admission(stale)?;
        let mut spec = kernel_route_fixtures::memory_decision_spec(
            "mem-stated",
            &scope,
            "PROJECT_RULES",
            "User stated: The limit is 300.",
        );
        spec.source_id = crate::memory_capture::CAPTURE_SOURCE_ID.to_string();
        spec.source_kind = "assistant".to_string();
        spec.payload.rationale =
            json!({ "contested_by": { "memory": "mem-report", "stated_seq": 1 } }).to_string();
        envelope.insert_decision(spec)?;
        verify_on(envelope, "mem-stated", ("assistant", "memory_capture", 1))
    });
    let (first, m0) = s.m0().await;
    assert!(
        m0.contains(&format!("by mem-report: \"{report}\"")),
        "{first}"
    );
    assert!(!m0.contains(&format!("mem-report: {report}")), "{first}");
    // A new fact moves the block, and the hold keeps the quoting m0.
    s.write("mem-later", "A later rule.");
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");

    s.change("retire-report", |envelope| {
        envelope.retire_decision("mem-report").map(drop)
    });
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(m0.contains("User stated: The limit is 300."), "{m0}");
    assert!(!m0.contains("mem-report") && !m0.contains(report), "{m0}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_session_that_moves_to_another_project_rebuilds_native_pi_m0() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let other = s._dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    let moved = bind_project(&s.handler, &other, 8, native_config_with_a_live_chain());
    s.write("mem-a", "Project A rule.");
    kernel_route_fixtures::commit_verified_memory(
        &s.kernel,
        "write-mem-b",
        "mem-b",
        &moved.kernel_project.scope_id(),
        "PROJECT_RULES",
        "Project B rule.",
    );
    let (first, m0) = s.m0().await;
    assert!(
        m0.contains("Project A rule.") && !m0.contains("Project B rule."),
        "{first}"
    );

    let rebuilt = serve_on(&s.handler, 8, &s.rows, (1_000, 200_000)).await;
    assert_eq!(rebuilt["action"], "HARD", "{rebuilt}");
    let m0 = &synthetic_texts(&rebuilt["native_messages"])[0];
    assert!(
        m0.contains("Project B rule.") && !m0.contains("Project A rule."),
        "{m0}"
    );
}

/// Ingests `text` as evidence `evidence` asserted at `sensitivity`. Another ingest of the same
/// bytes at a stricter class tightens every evidence row of those bytes, without a commit to the
/// rows that cite them.
fn ingest_evidence(
    kernel: &kernel::KernelStore,
    evidence: &str,
    text: &str,
    sensitivity: kernel::Sensitivity,
) {
    let key = format!("ingest-{evidence}-{}", sensitivity.as_str());
    kernel
        .commit(
            kernel_route_fixtures::intent(&format!("{key}-domain")),
            |envelope| {
                kernel_route_fixtures::ensure_domain(
                    envelope,
                    kernel_route_fixtures::MEMORY_DOMAIN,
                )?;
                Ok(String::new())
            },
        )
        .unwrap();
    let payload = text.as_bytes().to_vec();
    let mut request = kernel_route_fixtures::intent(&key);
    request.request_digest = kernel::source_identity::identity_digest(&payload);
    kernel
        .ingest_exact_artifact(kernel::ArtifactIngestRequest {
            intent: request,
            payload,
            evidence_id: evidence.to_string(),
            object_id: format!("{evidence}-object"),
            object_kind: "evidence".to_owned(),
            domain_id: kernel_route_fixtures::MEMORY_DOMAIN.to_owned(),
            source_kind: "messages".to_owned(),
            source_id: format!("native/{evidence}"),
            source_revision: 1,
            media_type: "text/plain".to_owned(),
            retention_class: "canonical".to_owned(),
            retain_until: None,
            asserted_sensitivity: sensitivity,
            provider_egress: kernel::ProviderEgress::RemoteAllowed,
            // Repository provenance lets an inspected payload keep a normal class.
            provenance: Some(kernel::RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
        })
        .unwrap();
}

const CITED: &str = "The cited release calendar.";

impl NativeMemory {
    /// Writes verified fact `id` citing evidence `evidence`.
    fn write_citing(&self, id: &str, summary: &str, evidence: &str) {
        let scope = self.bound.kernel_project.scope_id();
        self.change(&format!("write-{id}"), |envelope| {
            kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
            let mut spec =
                kernel_route_fixtures::memory_decision_spec(id, &scope, "PROJECT_RULES", summary);
            spec.evidence_id = Some(evidence.to_string());
            envelope.insert_decision(spec)?;
            kernel_route_fixtures::verify_decision(envelope, id)
        });
    }

    fn inventory_payload(&self) -> String {
        let core = self.store.load("ses").unwrap().core;
        let unit = core
            .frozen_units
            .iter()
            .find(|unit| unit.key == "m0-inventory");
        unit.unwrap().frozen_payload.clone()
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_correction_of_a_cited_fact_rebuilds_native_pi_m0_and_a_later_tightening_leaves_it() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    ingest_evidence(&s.kernel, "ev-cited", CITED, kernel::Sensitivity::Normal);
    s.write_citing("mem-cited", "Cited rule.", "ev-cited");
    let (first, m0) = s.m0().await;
    assert!(m0.contains("mem-cited: Cited rule."), "{first}");
    s.change("correct-cited", |envelope| {
        let spec = successor(&s, "mem-corrected", "mem-cited-lineage", 2);
        envelope.supersede_decision("mem-cited", spec)?;
        verify_on(envelope, "mem-corrected", ("repo", "mem-cited-lineage", 2))
    });
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(!m0.contains("Cited rule."), "{m0}");
    assert!(m0.contains("mem-corrected: Successor rule."), "{m0}");
    // The corrected fact's evidence tightens; the rebuilt m0 holds only its successor.
    ingest_evidence(
        &s.kernel,
        "ev-cited-again",
        CITED,
        kernel::Sensitivity::Sensitive,
    );
    let steady = s.pass().await;
    assert_eq!(steady["action"], "SOFT+", "{steady}");
    assert_eq!(
        steady["native_messages"], rebuilt["native_messages"],
        "{steady}"
    );
}

/// Writes `mem-stated`, a capture statement, and `mem-report`, a verified report, in one commit;
/// `contested` records a contest of the statement by the report.
fn write_statement_and_report(s: &NativeMemory, contested: bool) {
    let scope = s.bound.kernel_project.scope_id();
    s.change("statement-and-report", |envelope| {
        kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
        let spec = kernel_route_fixtures::memory_decision_spec(
            "mem-report",
            &scope,
            "PROJECT_RULES",
            REPORT,
        );
        envelope.insert_decision(spec)?;
        kernel_route_fixtures::verify_decision(envelope, "mem-report")?;
        let mut spec = statement(&scope, "mem-stated", 1);
        if contested {
            spec.payload.rationale =
                json!({ "contested_by": { "memory": "mem-report", "stated_seq": 1 } }).to_string();
        }
        envelope.insert_decision(spec)?;
        verify_on(envelope, "mem-stated", ("assistant", "memory_capture", 1))
    });
}

const REPORT: &str = "Assistant reported: the limit is 500.";

/// A capture statement `id` at revision `revision` of the capture lineage.
fn statement(scope: &str, id: &str, revision: i64) -> kernel::DecisionSpec {
    let mut spec = kernel_route_fixtures::memory_decision_spec(
        id,
        scope,
        "PROJECT_RULES",
        "User stated: The limit is 300.",
    );
    spec.source_id = crate::memory_capture::CAPTURE_SOURCE_ID.to_string();
    spec.source_kind = "assistant".to_string();
    spec.source_revision = revision;
    spec
}

#[tokio::test(flavor = "current_thread")]
async fn a_fact_withdrawn_from_its_row_and_still_quoted_rebuilds_native_pi_m0_once() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    write_statement_and_report(&s, true);
    let (first, m0) = s.m0().await;
    assert!(m0.contains(&format!("mem-report: {REPORT}")), "{first}");
    assert!(
        m0.contains(&format!("by mem-report: \"{REPORT}\"")),
        "{first}"
    );
    // The report leaves the block as a row and stays quotable as a labeled report.
    s.change("stale-report", |envelope| {
        let classes = (
            kernel::SourceClass::TrustedLocalCode,
            kernel::TaintClass::CurrentCode,
        );
        let stale = kernel_route_fixtures::admission(
            "mem-report",
            kernel::EventKind::MarkStale,
            None,
            classes,
        );
        envelope.record_admission(stale).map(drop)
    });
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(!m0.contains(&format!("mem-report: {REPORT}")), "{m0}");
    assert!(m0.contains(&format!("by mem-report: \"{REPORT}\"")), "{m0}");
    let inventory: Value = serde_json::from_str(&s.inventory_payload()).unwrap();
    assert_eq!(inventory["contests"], json!(["mem-report"]), "{inventory}");
    assert_eq!(
        inventory["facts"],
        json!([["mem-stated", 1]]),
        "{inventory}"
    );
    let steady = s.pass().await;
    assert_eq!(
        (steady["action"].clone(), steady["committed"].clone()),
        (json!("SOFT+"), json!(false)),
        "{steady}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_contest_recorded_after_the_freeze_rebuilds_native_pi_m0() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    write_statement_and_report(&s, false);
    let (first, m0) = s.m0().await;
    assert!(m0.contains("User stated: The limit is 300."), "{first}");
    assert!(!m0.contains("contested"), "{first}");
    // Capture records a contest by writing the statement's successor with the contest.
    let scope = s.bound.kernel_project.scope_id();
    s.change("contest-stated", |envelope| {
        let mut spec = statement(&scope, "mem-stated-contested", 2);
        spec.payload.rationale =
            json!({ "contested_by": { "memory": "mem-report", "stated_seq": 1 } }).to_string();
        envelope.supersede_decision("mem-stated", spec)?;
        verify_on(
            envelope,
            "mem-stated-contested",
            ("assistant", "memory_capture", 2),
        )
    });
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(m0.contains(&format!("by mem-report: \"{REPORT}\"")), "{m0}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_kernel_restore_rebuilds_native_pi_m0_that_the_restored_history_lacks() {
    let config = DaemonConfig {
        memory_budget_tokens: 500.0,
        ..native_config_with_a_live_chain()
    };
    let s = NativeMemory::new(config).await;
    let rule = |name: &str| {
        format!(
            "{name} rule: {}",
            "keep the block within its budget ".repeat(40)
        )
    };
    s.write("mem-kept-out", &rule("Oldest"));
    s.write("mem-held", &rule("Held"));
    let (first, m0) = s.m0().await;
    assert!(m0.contains("mem-held: Held rule"), "{first}");
    s.write("mem-newest", &rule("Newest"));
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    // Another kernel history renders the same block, with no commit past m0's freeze and without
    // the fact m0 holds.
    let other = tempfile::tempdir().unwrap();
    let restored = kernel::KernelStore::open(other.path()).unwrap();
    ensure_project_scope(&restored, &s.bound, "restored-scope");
    let scope = s.bound.kernel_project.scope_id();
    for (id, name) in [("mem-kept-out", "Oldest"), ("mem-newest", "Newest")] {
        kernel_route_fixtures::commit_verified_memory(
            &restored,
            &format!("restored-{id}"),
            id,
            &scope,
            "PROJECT_RULES",
            &rule(name),
        );
    }
    let backups = tempfile::tempdir().unwrap();
    std::fs::set_permissions(
        backups.path(),
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700),
    )
    .unwrap();
    let backup = restored
        .backup(kernel::BackupRequest {
            destination_directory: backups.path().to_path_buf(),
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
            capture_pin_expires_at: None,
        })
        .unwrap();
    s.kernel.restore(&backup.destination_path).unwrap();
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(!m0.contains("Held rule"), "{m0}");
    assert!(m0.contains("mem-newest: Newest rule"), "{m0}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_session_that_moves_to_a_project_with_the_same_memory_rebuilds_native_pi_m0() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let other = s._dir.path().join("empty-project");
    std::fs::create_dir_all(&other).unwrap();
    bind_project(&s.handler, &other, 8, native_config_with_a_live_chain());
    // Neither project holds memory, so only the project tells the two compositions apart.
    let first = s.pass().await;
    assert_eq!(first["action"], "HARD", "{first}");
    let moved = serve_on(&s.handler, 8, &s.rows, (1_000, 200_000)).await;
    assert_eq!(
        moved["materialize_reason"], "project_memory_epoch",
        "{moved}"
    );
    let revision = |pass: &Value| pass["project_memory"]["revision"].clone();
    assert_eq!(revision(&moved), revision(&first), "{moved}");
}
