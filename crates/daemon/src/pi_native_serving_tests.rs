//! Native serving of the `pi` serializer profile through the typed transform handler against a
//! real store.

use super::fold_authority_handler_tests::{
    assert_native_state, bind_with, native_config, restarted,
};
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

/// Pi's own compaction takes messages out of the array as an undo does, and the codec shows its row as a message of the
/// user, whose id says no more than that the row is of Pi's own. The to-do list whose call it took stays, also where the
/// compaction left nothing beside its row. The next prompt alone is what an undo of the first turn leaves.
#[tokio::test(flavor = "current_thread")]
async fn a_to_do_list_stays_behind_a_compaction_of_pi_s_own() {
    let user = |id: &str, text: &str| json!({ "id": id, "message": { "role": "user", "content": text, "timestamp": 1 } });
    let compaction = json!({ "id": "eidnara:c0ffee00", "message": {
        "role": "compactionSummary", "summary": "earlier", "tokensBefore": 10, "timestamp": 4
    } });
    let next = user("4d5e6f70", "go on");
    for (behind, stays) in [
        (vec![compaction.clone(), next.clone()], true),
        (vec![compaction], true),
        (vec![next], false),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, _bound) = pi_handler(&producer, default_test_config()).await;
        let list_behind = async |rows: &[Value]| {
            let shared: Vec<Arc<Value>> = rows.iter().cloned().map(Arc::new).collect();
            let ck = ingress(codec::pi::decode_pi_rows(&shared).unwrap());
            let mut request = native_request("pi", ck, rows.to_vec());
            request["usage"] = json!(ModuleUsage {
                current_total_input_tokens: 5_000,
                context_limit_tokens: 50_000,
                ..ModuleUsage::default()
            });
            request["todo_tool_present"] = json!(true);
            request.as_object_mut().unwrap().remove("base_revision");
            let response = call_transform_request_on_channel(&handler, 7, request).await;
            assert_eq!(response["status"], "ok", "{response}");
            store.load("ses").unwrap().meta.last_todo_state
        };
        let todos = json!([
            { "content": "Replace the parser", "status": "in_progress", "priority": "high" }
        ]);
        let kept = list_behind(&[
        user("1a2b3c4d", "a prompt"),
        json!({ "id": "2b3c4d5e", "message": {
            "role": "assistant",
            "content": [{
                "type": "toolCall", "id": "call-1", "name": "todowrite", "arguments": { "todos": todos }
            }],
            "usage": {}, "stopReason": "toolUse", "timestamp": 2
        } }),
        json!({ "id": "3c4d5e6f", "message": {
            "role": "toolResult", "toolCallId": "call-1", "toolName": "todowrite",
            "content": [{ "type": "text", "text": "saved" }], "isError": false, "timestamp": 3
        } }),
    ])
    .await;
        assert!(kept.is_some());
        let list = list_behind(&behind).await;
        assert_eq!(list, kept.filter(|_| stays), "{behind:?}");
    }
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
    // The additive composition ends the block with the closing line, once.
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
        Self::loading(default_test_config(), config).await
    }

    /// With `loaded` in the configuration files, as the next session finds them, and `config` on the route of this one.
    async fn loading(loaded: DaemonConfig, config: DaemonConfig) -> Self {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, dir, project) = handler_with_store_and_kernel(producer, loaded).await;
        let bound = bind_project(&handler, &project, 7, config);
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
pub(crate) fn verify_on(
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
    let report = REPORT;
    s.change("contest", |envelope| {
        insert_statement_and_report(envelope, &scope, report, true)?;
        label_report(envelope)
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

/// Writes a verified capture statement and a report whose admission is chosen by the caller.
fn insert_statement_and_report(
    envelope: &mut kernel::Envelope<'_>,
    scope: &str,
    report: &str,
    contested: bool,
) -> Result<(), kernel::KernelError> {
    kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
    envelope.insert_decision(kernel_route_fixtures::memory_decision_spec(
        "mem-report",
        scope,
        "PROJECT_RULES",
        report,
    ))?;
    let mut spec = statement(scope, "mem-stated", 1);
    if contested {
        spec.payload.rationale =
            json!({ "contested_by": { "memory": "mem-report", "stated_seq": 1 } }).to_string();
    }
    envelope.insert_decision(spec)?;
    verify_on(envelope, "mem-stated", ("assistant", "memory_capture", 1))
}

fn write_statement_and_report(s: &NativeMemory, contested: bool) {
    let scope = s.bound.kernel_project.scope_id();
    s.change("statement-and-report", |envelope| {
        insert_statement_and_report(envelope, &scope, REPORT, contested)?;
        kernel_route_fixtures::verify_decision(envelope, "mem-report")
    });
}

const REPORT: &str = "Assistant reported: the limit is 500.";

fn report_event(
    envelope: &mut kernel::Envelope<'_>,
    kind: kernel::EventKind,
) -> Result<kernel::AdmissionDecision, kernel::KernelError> {
    envelope.record_admission(kernel_route_fixtures::admission(
        "mem-report",
        kind,
        None,
        (
            kernel::SourceClass::TrustedLocalCode,
            kernel::TaintClass::CurrentCode,
        ),
    ))
}

/// The report is active and quotable, with no promotion to a row of its own in the block.
fn label_report(envelope: &mut kernel::Envelope<'_>) -> Result<(), kernel::KernelError> {
    let admission = report_event(envelope, kernel::EventKind::Other)?;
    assert_eq!(admission.disposition, kernel::Disposition::Active);
    assert_eq!(admission.visibility, kernel::VisibilityRow::ExplicitLabeled);
    Ok(())
}

/// A project with the user's `statement` and the report that contests it, which has no line of its own.
async fn contested(report: &str, statement: &str) -> NativeMemory {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let scope = s.bound.kernel_project.scope_id();
    s.change("contested", |envelope| {
        kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
        envelope.insert_decision(kernel_route_fixtures::memory_decision_spec(
            "mem-report",
            &scope,
            "PROJECT_RULES",
            report,
        ))?;
        label_report(envelope)?;
        let mut stated = self::statement(&scope, "mem-stated", 1);
        stated.payload.summary = format!("User stated: {statement}");
        stated.payload.rationale =
            json!({ "contested_by": { "memory": "mem-report", "stated_seq": 1 } }).to_string();
        envelope.insert_decision(stated)?;
        verify_on(envelope, "mem-stated", ("assistant", "memory_capture", 1))
    });
    s
}

/// The block of the summarizer's request with `rows`.
fn summarizers(rows: &[canonical_memory::CanonicalMemory]) -> String {
    crate::history_summarizer_prompt::render_history_summarizer_memory_block_with(
        rows,
        memory_render::RowHandle::ObjectId,
    )
}

/// A value that a statement opens with a quotation mark and does not close is one that the scan finds where the contest
/// stands behind it. The contest stands ahead of it in the block, and the value is masked there as well, also where the
/// contest quotes nothing. The statement is the last line of its block, so no other quotation mark follows it.
#[tokio::test(flavor = "current_thread")]
async fn a_contested_statement_that_opens_a_quoted_value_is_shown_without_it() {
    for (open, report, quote) in [
        ('"', "It is ready.", ": \"It is ready.\""),
        ('"', "The script sets API_KEY=", ""),
        ('\'', "It isn't ready.", ": \"It isn't ready.\""),
        ('\'', "It isn't API_KEY=", ""),
    ] {
        let s = contested(report, &format!("token = {open}correct horse battery")).await;
        let (_, served) = s.m0().await;
        for block in [&served, &summarizers(&s.read())] {
            let opens = format!(" by mem-report{quote}): User stated: token = ");
            assert!(block.contains(&opens), "{open}, {report}: {block}");
            assert!(!block.contains("horse"), "{open}, {report}: {block}");
        }
    }
}

/// A contested statement whose scan fails with its contest behind it, since the quoted value is longer than a value can be,
/// is withheld whole. A replacement quotes nothing, so it closes no value: such a statement stands as it was stated.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_is_scanned_with_the_quotation_marks_that_its_own_mark_brings() {
    let filler = "plain filler words of a line ".repeat(2_000);
    let s = contested("It is ready.", &format!("token = \"{filler}")).await;
    let (_, served) = s.m0().await;
    for block in [&served, &summarizers(&s.read())] {
        let line = block.lines().find(|line| line.starts_with("mem-stated"));
        let line = line.unwrap();
        assert!(line.ends_with("): &lt;REDACTED:secret&gt;"), "{line}");
        assert!(!block.contains("filler"));
    }

    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let scope = s.bound.kernel_project.scope_id();
    let text = "User stated: token = \"correct horse battery";
    s.change("replaced", |envelope| {
        kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
        let mut spec = statement(&scope, "mem-stated", 1);
        spec.payload.summary = text.to_owned();
        spec.payload.rationale =
            json!({ "stated_seq": 1, "replaces_observation": { "recorded_seq": 1 } }).to_string();
        envelope.insert_decision(spec)?;
        verify_on(envelope, "mem-stated", ("assistant", "memory_capture", 1))
    });
    let (_, served) = s.m0().await;
    let line = format!(" that the user had not stated): {text}");
    assert!(
        served.lines().any(|shown| shown.ends_with(&line)),
        "{served}"
    );
}

/// The block writes a template such as `<token>` with entities, in which the scan no longer reads it as a template: the mask
/// would run through the quotation mark, the parenthesis and the colon that end the mark. Such a contest quotes nothing.
#[tokio::test(flavor = "current_thread")]
async fn a_contest_that_ends_in_a_template_leaves_the_end_of_its_mark_in_place() {
    let s = contested("Run the deploy with --token <token>", "Write main.").await;
    let (_, served) = s.m0().await;
    for block in [&served, &summarizers(&s.read())] {
        let line = block.lines().find(|line| line.starts_with("mem-stated"));
        let line = line.unwrap();
        assert!(
            line.ends_with(" by mem-report): User stated: Write main."),
            "{line}"
        );
    }
}

/// The scan of a whole block for secrets can take the quotation mark that ends a contest's excerpt for the one that opens a
/// value, and mask the statement behind it. Such a contest names its memory and quotes nothing, so the statement and the
/// line behind it stand whole in the stored first message and in the summarizer's block. Behind `API_KEY=` a cut
/// excerpt's ellipsis reads as the value, in the mark alone, so that quote stays with the ellipsis masked.
#[tokio::test(flavor = "current_thread")]
async fn a_contest_whose_quote_would_mask_its_statement_names_its_memory_alone() {
    for name in ["API_KEY=", "API_KEY='", "passphrase="] {
        let short = format!("The deploy script sets {name}");
        let long = format!("{:s<1$} {name}", "The script", 239 - name.len());
        let cut = format!("{long} and goes on.");
        for (report, statement) in [&short, &long, &cut]
            .into_iter()
            .flat_map(|report| [(report, "Write \"main\" in full."), (report, "Write main.")])
        {
            let case = format!("{report}, {statement}");
            let s = contested(report, statement).await;
            s.write("mem-tag", "Tag it \"v1\", don't wait.");
            let (_, served) = s.m0().await;
            let core = s.store.load("ses").unwrap().core;
            let stored = core.frozen_units.iter().find(|unit| unit.key == "m0");
            let mut rows = s.read();
            let shown_there = summarizers(&rows);
            let mark = if report == &cut && name == "API_KEY=" {
                format!(" by mem-report: \"{long}&lt;REDACTED:api_key&gt;\")")
            } else {
                " by mem-report)".to_owned()
            };
            let shown = format!(
                "{mark}: User stated: {statement}\nmem-tag: Tag it \"v1\", don't wait.\n</PROJECT_RULES>"
            );
            for block in [&served, &stored.unwrap().frozen_payload, &shown_there] {
                let (_, rows) = block.split_once("\nmem-stated (stated ").unwrap();
                assert!(rows.contains(&shown), "{case}: {block}");
                assert_eq!(
                    rows.contains("script"),
                    mark.contains("script"),
                    "{case}: {block}"
                );
            }
            // The same line with its quote is one that the scan masks.
            if report == &short && statement.contains('"') {
                let row = rows.iter_mut().find(|row| row.object_id == "mem-stated");
                let excerpt = canonical_memory::contest_excerpt(report);
                row.unwrap().mark = format!(" (contested by mem-report: {excerpt})");
                let masked = summarizers(&rows);
                assert!(!masked.contains(statement), "{case}: {masked}");
            }
        }
    }
}

/// A statement that is shown with what its sentence answers is one text of two spans. The one mark of its line, of a contest
/// or of the minute at which it was recorded, stands ahead of the colon and both spans behind it, under the id and under the
/// number.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_with_a_lead_takes_one_mark_ahead_of_both_of_its_spans() {
    for memory_numbered_block in [false, true] {
        let config = DaemonConfig {
            memory_numbered_block,
            ..native_config_with_a_live_chain()
        };
        let s = NativeMemory::new(config.clone()).await;
        let root = s.bound.kernel_project.root().to_str().unwrap();
        let binding = binding_with_harness(root, "pi", "ses");
        let binding = SessionBinding { config, ..binding };
        s.handler.bind_route(test_route(7), binding);
        let scope = s.bound.kernel_project.scope_id();
        let contested_by = json!({ "memory": "mem-report", "stated_seq": 1 });
        s.change("led", |envelope| {
            insert_statement_and_report(envelope, &scope, REPORT, false)?;
            label_report(envelope)?;
            for (id, revision, text, rationale) in [
                (
                    "mem-dated",
                    2,
                    "Yes, always.",
                    json!({ "lead": "Asked about tags" }),
                ),
                (
                    "mem-contested",
                    3,
                    "At most 300.",
                    json!({ "lead": "Asked about the limit", "contested_by": contested_by }),
                ),
            ] {
                let mut spec = statement(&scope, id, revision);
                spec.payload.summary = format!("User stated: {text}");
                spec.payload.rationale = rationale.to_string();
                envelope.insert_decision(spec)?;
                verify_on(envelope, id, ("assistant", "memory_capture", revision))?;
            }
            Ok(())
        });
        let at = |seq: i64| {
            let at = s.kernel.commit_recorded_at(seq).unwrap().unwrap();
            chrono::DateTime::from_timestamp_millis(at).unwrap()
        };
        let written = at(s.kernel.tip().unwrap());
        s.use_file("writer", "docs/release-notes.md", 1_000);
        let (_, m0) = s.m0().await;
        for (id, number, mark, spans) in [
            (
                "mem-dated",
                "2",
                format!(" [{}]", written.format("%Y-%m-%dT%H:%MZ")),
                "Asked about tags […] Yes, always.",
            ),
            (
                "mem-contested",
                "1",
                format!(
                    " (stated {}; contested {} by mem-report: \"{REPORT}\")",
                    at(1).format("%Y-%m-%d"),
                    written.format("%Y-%m-%d")
                ),
                "Asked about the limit […] At most 300.",
            ),
        ] {
            let handle = if memory_numbered_block { number } else { id };
            let shown: Vec<&str> = m0.lines().filter(|line| line.contains(spans)).collect();
            assert_eq!(shown, [format!("{handle}{mark}: User stated: {spans}")]);
        }
    }
}

/// A capture statement `id` at revision `revision` of the capture lineage.
pub(crate) fn statement(scope: &str, id: &str, revision: i64) -> kernel::DecisionSpec {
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

/// Admitting a labeled report and then marking it stale each changes only the line that
/// quotes it. Each change rebuilds the frozen native Pi block once.
#[tokio::test(flavor = "current_thread")]
async fn adding_and_withdrawing_a_quote_each_rebuilds_native_pi_m0_once() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let scope = s.bound.kernel_project.scope_id();
    s.change("statement-and-unadmitted-report", |envelope| {
        insert_statement_and_report(envelope, &scope, REPORT, true)
    });
    let (first, m0) = s.m0().await;
    let plain = s.read();
    assert_eq!(plain.len(), 1, "{plain:?}");
    assert_eq!(plain[0].object_id, "mem-stated");
    assert!(
        m0.contains("mem-stated: User stated: The limit is 300."),
        "{first}"
    );
    assert!(!m0.contains(REPORT), "{first}");

    let quote = format!("by mem-report: \"{REPORT}\"");
    for (step, quoted) in [("label-report", true), ("stale-report", false)] {
        s.change(step, |envelope| {
            if quoted {
                return label_report(envelope);
            }
            let admission = report_event(envelope, kernel::EventKind::MarkStale)?;
            assert_eq!(admission.disposition, kernel::Disposition::Stale);
            Ok(())
        });
        let rows = s.read();
        assert_eq!(rows.len(), 1, "{step}: {rows:?}");
        assert_eq!(rows[0].object_id, plain[0].object_id);
        assert_eq!(rows[0].category, plain[0].category);
        if quoted {
            assert!(rows[0].mark.contains(&quote), "{rows:?}");
        } else {
            assert_eq!(rows, plain, "the same statement without its quote");
        }
        let (rebuilt, m0) = s.m0().await;
        assert_eq!(rebuilt["action"], "HARD", "{step}: {rebuilt}");
        assert_eq!(
            rebuilt["materialize_reason"], "project_memory_epoch",
            "{rebuilt}"
        );
        let shown = if quoted {
            format!("{quote}): User stated: The limit is 300.")
        } else {
            "mem-stated: User stated: The limit is 300.".to_owned()
        };
        assert!(m0.contains(&shown), "{m0}");
        assert_eq!(m0.contains(&quote), quoted, "{step}: {m0}");
        assert_eq!(m0.contains(REPORT), quoted, "{step}: {m0}");
        assert!(!m0.contains(&format!("mem-report: {REPORT}")), "{m0}");
        let inventory: Value = serde_json::from_str(&s.inventory_payload()).unwrap();
        assert_eq!(
            inventory["lines"].as_array().map(Vec::len),
            Some(1),
            "{inventory}"
        );
        let steady = s.pass().await;
        assert_eq!(steady["action"], "SOFT+", "{step}: {steady}");
        assert_eq!(steady["committed"], false, "{step}: {steady}");
        assert_eq!(
            steady["native_messages"], rebuilt["native_messages"],
            "{steady}"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_verified_report_leaves_native_pi_m0_as_a_row_and_a_quote_when_marked_stale() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    write_statement_and_report(&s, true);
    let (first, m0) = s.m0().await;
    assert!(m0.contains(&format!("mem-report: {REPORT}")), "{first}");
    assert!(
        m0.contains(&format!("by mem-report: \"{REPORT}\"")),
        "{first}"
    );

    s.change("stale-verified-report", |envelope| {
        report_event(envelope, kernel::EventKind::MarkStale).map(drop)
    });
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(rebuilt["action"], "HARD", "{rebuilt}");
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(m0.contains("User stated: The limit is 300."), "{m0}");
    assert!(!m0.contains("mem-report") && !m0.contains(REPORT), "{m0}");
    let steady = s.pass().await;
    assert_eq!(steady["action"], "SOFT+", "{steady}");
    assert_eq!(steady["committed"], false, "{steady}");
    assert_eq!(
        steady["native_messages"], rebuilt["native_messages"],
        "{steady}"
    );
}

/// Stages the candidate that carries the source lineage of `mem-report`.
fn stage_report_lineage(kernel: &kernel::KernelStore) {
    let now = crate::now_ms();
    kernel
        .stage_candidate(kernel::StagingCandidateSpec {
            extraction_run_id: "report-mark-run".into(),
            candidate_id: "report-lineage-candidate".into(),
            extractor: "fixture".into(),
            source_kind: "repo".into(),
            source_id: "mem-report-lineage".into(),
            source_revision: 1,
            candidate_kind: "domain".into(),
            payload: "candidate for the report's lineage".into(),
            provenance: Some(kernel::RepositoryProvenance {
                repository_id: "repo".into(),
                revision: "fixture".into(),
            }),
            recorded_at: now,
            lease_expires_at: now + 60_000,
        })
        .unwrap();
}

/// Marks that lineage by `event`; the report's own admission stays active.
fn mark_report_lineage(
    kernel: &kernel::KernelStore,
    event: kernel::EventKind,
    marked: kernel::Disposition,
) {
    kernel
        .commit(
            kernel_route_fixtures::intent("mark-report-lineage"),
            |envelope| {
                let mut mark = kernel_route_fixtures::admission(
                    "mem-report",
                    event,
                    None,
                    (
                        kernel::SourceClass::TrustedLocalCode,
                        kernel::TaintClass::CurrentCode,
                    ),
                );
                mark.subject_object_id = None;
                mark.candidate_id = Some("report-lineage-candidate".into());
                assert_eq!(envelope.record_admission(mark)?.disposition, marked);
                let (own, _) = envelope.subject_admission("mem-report")?.unwrap();
                assert_eq!(own.disposition, kernel::Disposition::Active);
                Ok(String::new())
            },
        )
        .unwrap();
}

/// The report's lineage is marked after the facts read. Only a later block read omits its quote.
#[tokio::test(flavor = "current_thread")]
async fn a_lineage_mark_behind_the_pinned_block_read_changes_only_the_next_read() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let scope = s.bound.kernel_project.scope_id();
    write_quoted_report(&s.kernel, &scope, REPORT);
    stage_report_lineage(&s.kernel);

    let kernel = Arc::clone(&s.kernel);
    canonical_memory::cut_read_for_test("facts", move || {
        mark_report_lineage(
            &kernel,
            kernel::EventKind::MarkStale,
            kernel::Disposition::Stale,
        );
    });
    let pinned = s.read();
    assert_eq!(pinned.len(), 1, "{pinned:?}");
    assert!(pinned[0].mark.contains(REPORT), "{pinned:?}");
    let fresh = s.read();
    assert_eq!(fresh.len(), 1, "{fresh:?}");
    assert_eq!(fresh[0].object_id, pinned[0].object_id);
    assert!(!fresh[0].mark.contains(REPORT), "{fresh:?}");

    let marked_at = s.kernel.tip().unwrap();
    let future = ["mem-future-report".to_owned()];
    s.change("later-object-of-marked-lineage", |envelope| {
        let mut spec = kernel_route_fixtures::memory_decision_spec(
            &future[0],
            &scope,
            "PROJECT_RULES",
            REPORT,
        );
        spec.source_id = "mem-report-lineage".into();
        envelope.insert_decision(spec).map(drop)
    });
    assert!(
        s.kernel
            .contest_marked_ids_as_of(marked_at, &future, None)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        s.kernel
            .contest_marked_ids_as_of(s.kernel.tip().unwrap(), &future, None)
            .unwrap()
            .as_slice(),
        &future
    );
}

/// A report that only its source lineage marks stale or disputed stays what the plugins quote: a labeled row of the explicit
/// search, and in the chain's answer a live head with the caution of an active fact. The block's own read names it as marked
/// and shows no contest.
#[tokio::test(flavor = "current_thread")]
async fn a_mark_on_a_reports_lineage_alone_is_told_to_the_block_and_not_by_the_chain() {
    for (event, marked) in [
        (kernel::EventKind::MarkStale, kernel::Disposition::Stale),
        (
            kernel::EventKind::MarkDisputed,
            kernel::Disposition::Disputed,
        ),
    ] {
        let s = NativeMemory::new(native_config_with_a_live_chain()).await;
        let project = &s.bound.kernel_project;
        write_quoted_report(&s.kernel, &project.scope_id(), REPORT);
        stage_report_lineage(&s.kernel);
        let report = ["mem-report".to_owned()];
        let read =
            kernel_route_fixtures::read_request(project.root(), "ses", "explicit_search", None);
        let mut request =
            kernel_route_fixtures::route_request("kernel.chain", "ses", project.root());
        request["ids"] = json!(report);
        let told = async || {
            let ask = |request: &Value| {
                (s.handler).dispatch_value_for_test(test_route(7), request.clone())
            };
            let chain = tool_body(ask(&request).await)["chains"][0].take();
            let judged = ["state", "head_id", "head_live", "caution"].map(|of| chain[of].clone());
            let rows = tool_body(ask(&read).await)["rows"].take();
            let is_report = |row: &&Value| row["object"]["object_id"] == "mem-report";
            let row = rows.as_array().unwrap().iter().find(is_report).unwrap();
            assert_eq!(row["decision"]["payload"]["summary"], REPORT);
            assert_eq!(row["visibility"], "labeled");
            let tip = s.kernel.tip().unwrap();
            let marks = s.kernel.contest_marked_ids_as_of(tip, &report, None);
            let contested = s.read()[0].mark.contains("contested");
            (judged, marks.unwrap(), contested)
        };
        let quotable = [
            json!("resolved"),
            json!("mem-report"),
            json!(true),
            json!("inferred"),
        ];
        assert_eq!(told().await, (quotable.clone(), vec![], true));
        mark_report_lineage(&s.kernel, event, marked);
        assert_eq!(
            told().await,
            (quotable, report.to_vec(), false),
            "{marked:?}"
        );
    }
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

/// A daemon restart reopens the kernel. The pass after it proves m0 from its own read, which
/// shows every fact m0 holds, so m0 and every row are served as before with no HARD.
#[tokio::test(flavor = "current_thread")]
async fn a_daemon_restart_keeps_native_pi_m0_while_the_reopened_kernel_shows_its_facts() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    s.write("mem-native", "Serve the window additively.");
    let (first, m0) = s.m0().await;
    assert!(
        m0.contains("mem-native: Serve the window additively."),
        "{first}"
    );
    let NativeMemory {
        handler,
        store,
        _dir: dir,
        bound,
        kernel,
        rows,
    } = s;
    drop(kernel);
    handler
        .kernel
        .mark_unavailable(kernel_routes::UnavailableKind::Store);
    let restarted = Handler::with_producer_factory_config_resolver(
        Arc::new(TestProducerFactory {
            state: Arc::new(ProducerState::default()),
        }),
        default_test_config(),
        Arc::new(MissingSessionResolver),
    );
    restarted.install_store_for_test(Arc::clone(&store));
    restarted.kernel.set_expected(true);
    let root = dir.path().join("kernel");
    let cancel = restarted.cancel.clone();
    restarted
        .kernel
        .open(root, StoreOpenPolicy::default(), cancel)
        .await;
    assert_eq!(restarted.kernel.state(), kernel_routes::KernelState::Ready);
    restarted.bind_route(test_route(7), bound);
    let after = serve(&restarted, &rows, 1_000, 200_000).await;
    assert_eq!(after["action"], "SOFT+", "{after}");
    assert_eq!(
        after["native_messages"], first["native_messages"],
        "{after}"
    );
}

/// A published backup of `store` and the private directory that holds it.
fn backup_of(store: &kernel::KernelStore) -> (tempfile::TempDir, std::path::PathBuf) {
    let backups = tempfile::tempdir().unwrap();
    std::fs::set_permissions(
        backups.path(),
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700),
    )
    .unwrap();
    let backup = store
        .backup(kernel::BackupRequest {
            destination_directory: backups.path().to_path_buf(),
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
            capture_pin_expires_at: None,
        })
        .unwrap();
    (backups, backup.destination_path)
}

impl NativeMemory {
    /// Writes project file `path` and records `session`'s use of it at `used_ms`.
    fn use_file(&self, session: &str, path: &str, used_ms: i64) {
        let file = self.bound.kernel_project.root().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, path).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let project = &self.bound.kernel_project;
        crate::named_files::record(&self.kernel, project, session, path, used_ms, deadline)
            .unwrap();
    }

    /// The rows the memory read of a pass of this session renders.
    fn read(&self) -> Vec<canonical_memory::CanonicalMemory> {
        let (project, budget) = (
            &self.bound.kernel_project,
            self.bound.config.memory_budget_tokens,
        );
        match canonical_memory::read_project_memory(&self.handler.kernel, project, "ses", budget) {
            canonical_memory::CanonicalMemoryRead::Available(read) => read.rows().to_vec(),
            withheld => panic!("{withheld:?}"),
        }
    }
}

/// A file line is known by its path. Another session's use of a file m0 lists on the next UTC
/// day moves the line's record, count and last-use day and keeps native Pi m0, which serves the
/// line as composed, with no HARD; the file leaving the project rebuilds m0 without its line.
#[tokio::test(flavor = "current_thread")]
async fn a_newer_use_of_a_listed_file_keeps_native_pi_m0_and_its_removal_rebuilds_it() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let path = "docs/release-notes.md";
    s.use_file("writer-a", path, 1_000);
    let (first, m0) = s.m0().await;
    let line = format!("{path} (the agent used it in 1 earlier session, last on 1970-01-01");
    assert!(m0.contains(&line), "{first}");
    s.use_file("writer-b", path, 86_400_000 + 2_000);
    let newer = format!("{path} (the agent used it in 2 earlier sessions, last on 1970-01-02");
    let fresh = s.read();
    assert!(
        fresh.iter().any(|row| row.content.starts_with(&newer)),
        "{fresh:?}"
    );
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    std::fs::remove_file(s.bound.kernel_project.root().join(path)).unwrap();
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(!m0.contains(path), "{m0}");
}

/// A restore that completes between two component reads of a read withholds the read, the memory
/// read and the facts-only read alike, through the incarnation check: after the facts, and after
/// the block-order marks, the read's last kernel query. The restored history's tip is at or above
/// the pinned commit and its rows serve every later read; the same read uninterrupted is served.
#[tokio::test(flavor = "current_thread")]
async fn a_restore_between_the_component_reads_of_a_memory_read_withholds_it() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    s.write("mem-native", "Serve the window additively.");
    let other = tempfile::tempdir().unwrap();
    let restored = kernel::KernelStore::open(other.path()).unwrap();
    ensure_project_scope(&restored, &s.bound, "restored-scope");
    let scope = s.bound.kernel_project.scope_id();
    for n in 0.. {
        if restored.tip().unwrap() >= s.kernel.tip().unwrap() {
            break;
        }
        let id = format!("mem-restored-{n}");
        let (key, rule) = (format!("restored-{n}"), format!("Restored rule {n}."));
        kernel_route_fixtures::commit_verified_memory(
            &restored,
            &key,
            &id,
            &scope,
            "PROJECT_RULES",
            &rule,
        );
    }
    let (_backups, backup) = backup_of(&restored);
    let (project, budget) = (&s.bound.kernel_project, s.bound.config.memory_budget_tokens);
    let handle = memory_render::RowHandle::ObjectId;
    let memory =
        || canonical_memory::read_project_memory(&s.handler.kernel, project, "ses", budget);
    let facts =
        || canonical_memory::read_project_facts(&s.handler.kernel, project, "ses", budget, handle);
    let reads: [&dyn Fn() -> canonical_memory::CanonicalMemoryRead; 2] = [&memory, &facts];
    for (read, point) in reads
        .into_iter()
        .flat_map(|read| [(read, "facts"), (read, "marks")])
    {
        let served = read();
        assert!(
            matches!(served, canonical_memory::CanonicalMemoryRead::Available(_)),
            "{served:?}"
        );
        let (kernel, backup) = (Arc::clone(&s.kernel), backup.clone());
        canonical_memory::cut_read_for_test(point, move || {
            kernel.restore(&backup).unwrap();
        });
        // The incarnation check refuses the read as invalid input.
        let cut = read();
        let refused = matches!(&cut, canonical_memory::CanonicalMemoryRead::Withheld(outcome)
            if outcome.state_key() == "invalid:invalid_input");
        assert!(refused, "{point:?} {cut:?}");
    }
}

/// The inventory holds digests alone, so redaction in the Memory Store keeps it as written: two
/// listed paths whose JSON array the redactor rewrites, while it keeps each path alone, go through
/// the store, and the next pass keeps native Pi m0 and commits nothing.
#[tokio::test(flavor = "current_thread")]
async fn adjacent_paths_the_redactor_rewrites_go_through_the_store_and_keep_native_pi_m0() {
    let paths = ["src/auth.rs", "docker-compose.v2.yml"];
    let listed = |paths: &[&str]| json!({ "paths": paths }).to_string();
    let redact = |text: &str| context_core::redaction::redact_durable_text(text).text;
    assert_ne!(redact(&listed(&paths)), listed(&paths));
    for path in paths {
        assert_eq!(redact(&listed(&[path])), listed(&[path]), "{path}");
    }
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    for (path, used_ms) in paths.into_iter().zip([2_000, 1_000]) {
        s.use_file("writer", path, used_ms);
    }
    let (first, m0) = s.m0().await;
    assert!(paths.iter().all(|path| m0.contains(path)), "{first}");
    let payload = s.inventory_payload();
    let stored: canonical_memory::MemoryInventory = serde_json::from_str(&payload).unwrap();
    assert_eq!(stored.lines.len(), 2, "{payload}");
    let steady = s.pass().await;
    assert_eq!(
        (steady["action"].clone(), steady["committed"].clone()),
        (json!("SOFT+"), json!(false)),
        "{steady}"
    );
}

/// A listed file stays shown while its records are eligible and it ranks among the 32 paths the
/// read checks. A ninth file that another session uses last ranks above the eighth listed one, and
/// native Pi m0 holds with its rows as composed; the displaced file's removal rebuilds m0 although
/// the eight lines the read delivers stay the same.
#[tokio::test(flavor = "current_thread")]
async fn a_ninth_file_keeps_native_pi_m0_and_the_displaced_files_removal_rebuilds_it() {
    let config = DaemonConfig {
        memory_budget_tokens: 16_000.0,
        ..native_config_with_a_live_chain()
    };
    let s = NativeMemory::new(config).await;
    let path = |n: i64| format!("src/file-{n}.rs");
    for n in 1..=8 {
        s.use_file("writer", &path(n), n * 1_000);
    }
    let (first, m0) = s.m0().await;
    assert!(
        (1..=8).all(|n| m0.contains(&format!("{} (", path(n)))),
        "{first}"
    );
    s.use_file("writer", &path(9), 9_000);
    let listed = s.read();
    assert!(
        !listed.iter().any(|row| row.content.starts_with(&path(1))),
        "{listed:?}"
    );
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    std::fs::remove_file(s.bound.kernel_project.root().join(path(1))).unwrap();
    assert_eq!(s.read(), listed);
    let rebuilt = s.pass().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
}

/// Commits to `kernel`, in the project of `scope`, the capture statement `mem-stated` of `text`
/// whose rationale records `lead`, at the lineage `(source_kind, source_id)`.
fn write_led_statement(
    kernel: &kernel::KernelStore,
    scope: &str,
    (text, lead): (&str, &str),
    lineage: (&str, &str),
) {
    let commit = kernel.commit(kernel_route_fixtures::intent("led-statement"), |envelope| {
        kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
        let mut spec = statement(scope, "mem-stated", 1);
        spec.payload.summary = format!("User stated: {text}");
        spec.payload.rationale = json!({ "lead": lead }).to_string();
        (spec.source_kind, spec.source_id) = (lineage.0.to_owned(), lineage.1.to_owned());
        envelope.insert_decision(spec)?;
        verify_on(envelope, "mem-stated", (lineage.0, lineage.1, 1)).map(|()| String::new())
    });
    commit.unwrap();
}

/// A restore to a history that keeps a statement's id, source revision and kind and changes its
/// text, its lead, or its lineage, which takes the lead mark off, takes a project-memory HARD on
/// native Pi, and the old line is absent from the whole response. The control restores the same
/// statement and keeps m0.
#[tokio::test(flavor = "current_thread")]
async fn a_restore_that_changes_a_statements_text_or_lead_mark_alone_rebuilds_native_pi_m0() {
    let capture = ("assistant", crate::memory_capture::CAPTURE_SOURCE_ID);
    let held = ("The limit is 300.", "Asked about the upload limit");
    let line = format!(
        "User stated: {}{}{}",
        held.1,
        crate::memory_capture::SPAN_BREAK,
        held.0
    );
    for (restored_statement, lineage, kept) in [
        (held, capture, true),
        (("The limit is 400.", held.1), capture, false),
        ((held.0, "Asked about the download limit"), capture, false),
        (held, ("repo", "mem-stated-lineage"), false),
    ] {
        let s = NativeMemory::new(native_config_with_a_live_chain()).await;
        let scope = s.bound.kernel_project.scope_id();
        write_led_statement(&s.kernel, &scope, held, capture);
        let (first, m0) = s.m0().await;
        assert!(m0.contains(&line), "{first}");
        let other = tempfile::tempdir().unwrap();
        let restored = kernel::KernelStore::open(other.path()).unwrap();
        ensure_project_scope(&restored, &s.bound, "restored-scope");
        write_led_statement(&restored, &scope, restored_statement, lineage);
        let (_backups, backup) = backup_of(&restored);
        s.kernel.restore(&backup).unwrap();
        let after = s.pass().await;
        if kept {
            assert_eq!(after["action"], "SOFT+", "{after}");
            assert_eq!(
                after["native_messages"], first["native_messages"],
                "{after}"
            );
            continue;
        }
        assert_eq!(
            after["materialize_reason"], "project_memory_epoch",
            "{after}"
        );
        let whole = after.to_string();
        assert!(!whole.contains(&line), "{whole}");
    }
}

/// Another session's first use of a project file makes the read list a file and date the user's
/// statement m0 holds. A statement's recorded minute is outside the proof, so native Pi m0 stays;
/// the file's removal empties the list and takes the minute off again, and m0 stays.
#[tokio::test(flavor = "current_thread")]
async fn another_sessions_first_file_use_dates_a_held_statement_and_keeps_native_pi_m0() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    write_statement_and_report(&s, false);
    let (first, m0) = s.m0().await;
    let statement = "User stated: The limit is 300.";
    let undated = format!("mem-stated: {statement}");
    assert!(m0.contains(&undated), "{first}");
    let path = "docs/release-notes.md";
    s.use_file("writer", path, 1_000);
    let dated = s.read();
    let minute = |row: &canonical_memory::CanonicalMemory| {
        row.content == statement && row.mark.starts_with(" [")
    };
    assert!(dated.iter().any(minute), "{dated:?}");
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    std::fs::remove_file(s.bound.kernel_project.root().join(path)).unwrap();
    let undated = s.read();
    assert!(!undated.iter().any(minute), "{undated:?}");
    let kept = s.pass().await;
    assert_eq!(kept["action"], "SOFT+", "{kept}");
    assert_eq!(kept["native_messages"], first["native_messages"], "{kept}");
}

/// A statement whose own text ends in a bracketed minute keeps native Pi m0 when another session's
/// first file use dates it, and when the file's removal takes the read's minute off again: the
/// proof leaves out each trailing minute of a statement.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_that_ends_in_a_minute_of_its_own_keeps_native_pi_m0_dated_and_undated() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let scope = s.bound.kernel_project.scope_id();
    let stored = "User stated: Deploy after [2026-01-03T09:30Z]";
    s.change("bracketed-statement", |envelope| {
        kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
        let mut spec = statement(&scope, "mem-stated", 1);
        spec.payload.summary = stored.to_owned();
        envelope.insert_decision(spec)?;
        verify_on(envelope, "mem-stated", ("assistant", "memory_capture", 1))
    });
    let (first, m0) = s.m0().await;
    assert!(m0.contains(&format!("mem-stated: {stored}")), "{first}");
    let dated = |rows: Vec<canonical_memory::CanonicalMemory>| {
        rows.iter()
            .any(|row| row.content == stored && row.mark.starts_with(" ["))
    };
    let path = "docs/release-notes.md";
    s.use_file("writer", path, 1_000);
    assert!(dated(s.read()));
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    std::fs::remove_file(s.bound.kernel_project.root().join(path)).unwrap();
    assert!(!dated(s.read()));
    let kept = s.pass().await;
    assert_eq!(kept["action"], "SOFT+", "{kept}");
    assert_eq!(kept["native_messages"], first["native_messages"], "{kept}");
}

/// Commits to `kernel`, in the project of `scope`, the labeled report `mem-report` of `report`
/// and the capture statement `mem-stated` that it contests.
fn write_quoted_report(kernel: &kernel::KernelStore, scope: &str, report: &str) {
    let commit = kernel.commit(kernel_route_fixtures::intent("quoted-report"), |envelope| {
        insert_statement_and_report(envelope, scope, report, true)?;
        label_report(envelope)?;
        Ok(String::new())
    });
    commit.unwrap();
}

/// A restore to a history that keeps a contested statement's id, revision and stored text and
/// changes only the text of the labeled report it quotes: a fresh read's line differs from m0's
/// in the quoted excerpt alone, and native Pi m0 takes one project-memory HARD that serves the new
/// quote and not the old, then a steady pass. The control restores the same report and keeps m0.
#[tokio::test(flavor = "current_thread")]
async fn a_restore_that_changes_only_a_quoted_reports_text_rebuilds_native_pi_m0_once() {
    let quote = |report: &str| format!("by mem-report: \"{report}\")");
    let mark = |rows: Vec<canonical_memory::CanonicalMemory>| {
        let stated = rows.into_iter().find(|row| row.object_id == "mem-stated");
        stated.map(|row| row.mark)
    };
    for (restored_report, kept) in [
        (REPORT, true),
        ("Assistant reported: the limit is 400.", false),
    ] {
        let s = NativeMemory::new(native_config_with_a_live_chain()).await;
        let scope = s.bound.kernel_project.scope_id();
        write_quoted_report(&s.kernel, &scope, REPORT);
        let (first, m0) = s.m0().await;
        assert!(m0.contains(&quote(REPORT)), "{first}");
        let held = mark(s.read()).unwrap();
        let other = tempfile::tempdir().unwrap();
        let restored = kernel::KernelStore::open(other.path()).unwrap();
        ensure_project_scope(&restored, &s.bound, "restored-scope");
        write_quoted_report(&restored, &scope, restored_report);
        let (_backups, backup) = backup_of(&restored);
        s.kernel.restore(&backup).unwrap();
        let fresh = held.replace(&quote(REPORT), &quote(restored_report));
        assert_eq!(mark(s.read()), Some(fresh));
        let after = s.pass().await;
        if kept {
            assert_eq!(after["action"], "SOFT+", "{after}");
            assert_eq!(
                after["native_messages"], first["native_messages"],
                "{after}"
            );
            continue;
        }
        assert_eq!(
            after["materialize_reason"], "project_memory_epoch",
            "{after}"
        );
        let m0 = &synthetic_texts(&after["native_messages"])[0];
        assert!(
            m0.contains(&quote(restored_report)) && !m0.contains(REPORT),
            "{m0}"
        );
        let steady = s.pass().await;
        assert_eq!(
            (steady["action"].clone(), steady["committed"].clone()),
            (json!("SOFT+"), json!(false)),
            "{steady}"
        );
    }
}

/// A restore that moves the words of a replacement from the mark to the end of the statement's own text, or back, leaves
/// the statement's digest as it is. A fresh read shows another line, and native Pi keeps the m0 that it composed.
#[tokio::test(flavor = "current_thread")]
async fn a_restore_that_moves_a_marks_words_into_the_text_keeps_native_pi_m0() {
    const TEXT: &str = "User stated: The limit is 300.";
    const MARK: &str = " (stated unknown date; it replaces a value recorded unknown date that the user had not stated)";
    // Both commits are later than the row's own, so the mark dates neither.
    let record = json!({ "stated_seq": 99, "replaces_observation": { "recorded_seq": 99 } });
    let typed = format!("{TEXT}{MARK}");
    let marked = (TEXT, record.to_string());
    let typed = (typed.as_str(), String::new());
    let write = |kernel: &kernel::KernelStore, scope: &str, held: &(&str, String)| {
        let commit = kernel.commit(kernel_route_fixtures::intent("statement"), |envelope| {
            kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
            let mut spec = statement(scope, "mem-stated", 1);
            spec.payload.summary = held.0.to_owned();
            spec.payload.rationale = held.1.clone();
            envelope.insert_decision(spec)?;
            verify_on(envelope, "mem-stated", ("assistant", "memory_capture", 1))
                .map(|()| String::new())
        });
        commit.unwrap();
    };
    let marked_line = format!("mem-stated{MARK}: {TEXT}");
    let typed_line = format!("mem-stated: {TEXT}{MARK}");
    for (before, shown, after, fresh) in [
        (&marked, &marked_line, &typed, &typed_line),
        (&typed, &typed_line, &marked, &marked_line),
    ] {
        let s = NativeMemory::new(native_config_with_a_live_chain()).await;
        let scope = s.bound.kernel_project.scope_id();
        write(&s.kernel, &scope, before);
        let (first, m0) = s.m0().await;
        assert!(m0.lines().any(|line| line == shown), "{m0}");
        let other = tempfile::tempdir().unwrap();
        let restored = kernel::KernelStore::open(other.path()).unwrap();
        ensure_project_scope(&restored, &s.bound, "restored-scope");
        write(&restored, &scope, after);
        let (_backups, backup) = backup_of(&restored);
        s.kernel.restore(&backup).unwrap();
        let lines: Vec<String> = (s.read().iter())
            .map(memory_render::render_memory_line)
            .collect();
        assert_eq!(lines, [fresh.as_str()]);
        let held = s.pass().await;
        assert_eq!(held["project_memory_epoch"], "held", "{held}");
        assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    }
}

/// A read whose row cap is one keeps the newer of two facts and leaves out the older one, which
/// native Pi m0 holds and which stays live and unchanged. A read under the read's own caps at the
/// same tip shows m0's line, and m0 holds; the capped read, which reports itself truncated, takes
/// one project-memory HARD whose m0 serves the newer fact alone, and the same capped read next is
/// steady.
#[tokio::test(flavor = "current_thread")]
async fn a_read_whose_row_cap_leaves_out_a_held_fact_rebuilds_native_pi_m0_once() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    s.write("mem-older", "Older rule.");
    let (first, m0) = s.m0().await;
    assert!(m0.contains("mem-older: Older rule."), "{first}");
    s.write("mem-newer", "Newer rule.");
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    canonical_memory::cap_reads_for_test(&s.bound.kernel_project, (1, 1 << 20));
    let (project, budget) = (&s.bound.kernel_project, s.bound.config.memory_budget_tokens);
    match canonical_memory::read_project_memory(&s.handler.kernel, project, "ses", budget) {
        canonical_memory::CanonicalMemoryRead::Available(read) => {
            let ids: Vec<&str> = read
                .rows()
                .iter()
                .map(|row| row.object_id.as_str())
                .collect();
            assert!(read.truncated() && ids == ["mem-newer"], "{read:?}");
        }
        withheld => panic!("{withheld:?}"),
    }
    let (rebuilt, m0) = s.m0().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
    assert!(
        m0.contains("mem-newer: Newer rule.") && !m0.contains("Older rule."),
        "{m0}"
    );
    let steady = s.pass().await;
    assert_eq!(
        (steady["action"].clone(), steady["committed"].clone()),
        (json!("SOFT+"), json!(false)),
        "{steady}"
    );
}

/// A file m0 lists stays shown while it ranks among the 32 paths the read checks. Another
/// session's uses of 31 other files rank them above it, and at rank 32 native Pi m0 holds with its
/// rows as composed; one more such file puts it at rank 33, past the paths the read checks, and m0
/// is rebuilt while the file and its record stay as they were.
#[tokio::test(flavor = "current_thread")]
async fn a_listed_file_keeps_native_pi_m0_at_rank_32_and_rebuilds_it_at_rank_33() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    let listed = "src/listed.rs";
    s.use_file("writer", listed, 1_000);
    let (first, m0) = s.m0().await;
    assert!(m0.contains(&format!("{listed} (")), "{first}");
    let other = |n: i64| format!("src/other-{n:02}.rs");
    for n in 1..=31 {
        s.use_file("writer", &other(n), 1_000 + n * 1_000);
    }
    let held = s.pass().await;
    assert_eq!(held["project_memory_epoch"], "held", "{held}");
    assert_eq!(held["native_messages"], first["native_messages"], "{held}");
    s.use_file("writer", &other(32), 33_000);
    let rebuilt = s.pass().await;
    assert_eq!(
        rebuilt["materialize_reason"], "project_memory_epoch",
        "{rebuilt}"
    );
}

/// The answer of a Pi pass and `session.status` name each configured model that Pi does not have, and say whether the summarizer has another. A name the user has changed is gone from both while the Pi backend still remembers it, and an OpenCode session hears nothing of Pi's models.
#[tokio::test(flavor = "current_thread")]
async fn a_pi_session_is_told_which_configured_models_pi_does_not_have() {
    let summarizers = |chain: &[&str]| DaemonConfig {
        model_chain: chain.iter().map(|model| (*model).to_owned()).collect(),
        ..default_test_config()
    };
    let missing = "openai/gpt-6";
    let whole = "openai/gpt-6.3-astra";
    let mut stage1 = summarizers(&[whole]);
    stage1.memory_reviewer.stage1_model = Some(missing.to_owned());
    let native = DaemonConfig {
        compaction_enabled: false,
        ..summarizers(&[missing])
    };
    let told = |summarizer_stopped: bool| {
        json!({
            "models": [{ "named": missing, "taken": whole }],
            "summarizer_stopped": summarizer_stopped,
        })
    };
    for (case, harness, config, expected) in [
        (
            "a fallback is left",
            "pi",
            summarizers(&[missing, whole]),
            Some(told(false)),
        ),
        (
            "no model is left",
            "pi",
            summarizers(&[missing]),
            Some(told(true)),
        ),
        ("the reviewer's own model", "pi", stage1, Some(told(false))),
        ("Pi compacts by itself", "pi", native, Some(told(false))),
        ("the name was changed", "pi", summarizers(&[whole]), None),
        (
            "another harness",
            "opencode",
            summarizers(&[missing, whole]),
            None,
        ),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, _store, _dir, project) = handler_with_store(producer, config);
        let refused = host_runtime::model_execution::pi::RefusedModels::default();
        let handler = handler.with_refused_models(refused.clone());
        // The route was opened while the configuration named the missing model alone.
        let mut bound = binding_with_harness(project.to_str().unwrap(), harness, "ses");
        bound.config = summarizers(&[missing]);
        handler.bind_route(test_route(7), bound);
        let rows = pi_rows(&[ck("m1", 1, "hello")]);
        let status = async || {
            tool_body(
                handler
                    .handle_session_status_value(
                        test_route(7),
                        &json!({ "method": "session.status", "session_id": "ses" }),
                    )
                    .await,
            )
        };

        let before = serve(&handler, &rows, 100, 50_000).await;
        assert!(
            before["history_summarizer"].get("refused_models").is_none(),
            "{case}: {before}"
        );
        assert!(status().await.get("refused_models").is_none(), "{case}");

        refused.record(missing, whole);
        refused.record("openai/gpt-6.1", "openai/gpt-6.1-terra");
        let pass = serve(&handler, &rows, 100, 50_000).await;
        assert_eq!(
            pass["history_summarizer"].get("refused_models"),
            expected.as_ref(),
            "{case}"
        );
        assert_eq!(
            status().await.get("refused_models"),
            expected.as_ref(),
            "{case}"
        );
    }
}

/// Under Eidnara's fold authority a session is served at a second root, with an m0 that holds the document of the route's
/// own root alone. Its first root's note is not served there, and that root still is served it, also by the handler
/// behind a restart. A third root that a notes authority binds to the first root's notes project is served the note as
/// well: the handler asks with the project that the authority names.
#[tokio::test(flavor = "current_thread")]
async fn a_route_at_another_root_is_admitted_and_served_no_note_of_the_first() {
    const LOW: (u64, u64) = (1_000, 200_000);
    assert!(default_test_config().eidnara_folds());
    let (mut handler, mut store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let [other, bound] = ["other", "bound"].map(|name| dir.path().join(name));
    let documents = ["alpha", "beta", "gamma"].map(|name| format!("{name}-only document"));
    for (root, document) in [&project, &other, &bound].into_iter().zip(&documents) {
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(root.join("ARCHITECTURE.md"), document).unwrap();
    }
    let notes_project = project.to_str().unwrap();
    activate_module_authority(
        &store,
        "ctx",
        notes_project,
        bound.to_str().unwrap(),
        "notes",
    );
    crate::transform::deferred_notes::ready_note(&store, notes_project, "alpha note");
    let rows = pi_rows(&[ck("m1", 1, "hello"), ck("m2", 2, "again")]);
    let first = serve(&handler, &rows, LOW.0, LOW.1).await;
    assert_eq!(first["action"], "HARD", "{first}");
    assert_eq!(store.load("ses").unwrap().meta.eidnara_folds, Some(true));
    let notes = &synthetic_texts(&first["native_messages"])[1];
    assert!(notes.contains("alpha note"), "{notes}");

    for restart in [false, true] {
        if restart {
            drop((handler, store));
            (handler, store) = restarted(&dir).await;
            bind_with(&handler, &project, 7, default_test_config());
        }
        bind_with(&handler, &other, 8, default_test_config());
        bind_with(&handler, &bound, 9, default_test_config());
        let own = serve(&handler, &rows, LOW.0, LOW.1).await;
        let second = serve_on(&handler, 8, &rows, LOW).await;
        let third = serve_on(&handler, 9, &rows, LOW).await;
        for (at, response) in [&own, &second, &third].into_iter().enumerate() {
            assert_eq!(response["action"], "SOFT+", "{response}");
            let m0 = &synthetic_texts(&response["native_messages"])[0];
            let held = documents.each_ref().map(|document| m0.contains(document));
            assert_eq!(held, [0, 1, 2].map(|root| root == at), "route {at}: {m0}");
        }
        assert_eq!(own["native_messages"], first["native_messages"]);
        let native = &second["native_messages"];
        assert_eq!(synthetic_texts(native)[1], memory_render::M1_PLACEHOLDER);
        assert!(!second.to_string().contains("alpha note"), "{second}");
        assert_eq!(&synthetic_texts(&third["native_messages"])[1], notes);
    }
}

/// The path of a route is looked up once for each run of the transform. A link that is turned between the composition and the
/// commit leaves the row of the root whose document m0 holds, and a route that was bound elsewhere and whose link leads to that
/// root by now is served no stored m0: an edited document shows in its answer.
#[cfg(unix)]
#[tokio::test(flavor = "current_thread")]
async fn a_turned_link_neither_files_an_m0_under_another_root_nor_proves_one() {
    const TURNED: &str = "a-link-turned";
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let (other, link) = (dir.path().join("other"), dir.path().join("link"));
    std::fs::create_dir(&other).unwrap();
    let document = project.join("ARCHITECTURE.md");
    std::fs::write(&document, "alpha-only document").unwrap();
    let turn = |link: &Path, root: &Path| {
        let _ = std::fs::remove_file(link);
        std::os::unix::fs::symlink(root, link).unwrap();
    };
    let m0_of = async |channel: u16| {
        let rows = pi_rows(&[ck("m1", 1, "hello"), ck("m2", 2, "again")]);
        let shared: Vec<Arc<Value>> = rows.iter().cloned().map(Arc::new).collect();
        let ck = ingress(codec::pi::decode_pi_rows(&shared).unwrap());
        let mut request = request_with_usage(ck, 1_000, 200_000);
        request["serializer_profile"] = json!("pi");
        request["native_messages"] = json!(rows);
        request["session_id"] = json!(TURNED);
        let request = request.as_object_mut().unwrap();
        request.remove("base_revision");
        let answer = call_transform_request_on_channel(&handler, channel, json!(request)).await;
        let m0 = synthetic_texts(&answer["native_messages"]).swap_remove(0);
        (answer["action"].as_str().unwrap().to_owned(), m0)
    };

    turn(&link, &project);
    handler.bind_route(test_route(7), binding(link.to_str().unwrap(), TURNED));
    let (at, to) = (link.clone(), other.clone());
    crate::transform::install_transform_attempt_hook(TURNED, move || {
        std::fs::remove_file(&at).unwrap();
        std::os::unix::fs::symlink(&to, &at).unwrap();
    });
    let (action, m0) = m0_of(7).await;
    assert_eq!(action, "HARD");
    assert!(m0.contains("alpha-only document"), "{m0}");
    assert_eq!(std::fs::read_link(&link).unwrap(), other);
    let root = canonical_root(&project);
    assert_eq!(rows_of(&store, TURNED).2, [root.to_str().unwrap()]);

    std::fs::write(&document, "alpha-only document, edited").unwrap();
    handler.bind_route(test_route(8), binding(link.to_str().unwrap(), TURNED));
    turn(&link, &project);
    let (action, m0) = m0_of(8).await;
    assert_eq!(action, "SOFT+");
    assert!(m0.contains("alpha-only document, edited"), "{m0}");

    // The name of this directory cannot be handed on, so its fold proves nothing for any root.
    let lossy: &std::ffi::OsStr = std::os::unix::ffi::OsStrExt::from_bytes(b"lossy-\xFF");
    let lossy = dir.path().join(lossy);
    std::fs::create_dir(&lossy).unwrap();
    std::fs::write(lossy.join("ARCHITECTURE.md"), "lossy document").unwrap();
    turn(&link, &lossy);
    handler.bind_route(test_route(9), binding(link.to_str().unwrap(), "ses"));
    let rows = pi_rows(&[ck("m1", 1, "hello")]);
    let fold = serve_on(&handler, 9, &rows, (1_000, 200_000)).await;
    assert_eq!(fold["action"], "HARD");
    std::fs::write(lossy.join("ARCHITECTURE.md"), "lossy document, edited").unwrap();
    let kept = serve_on(&handler, 9, &rows, (1_000, 200_000)).await;
    assert_eq!(kept["action"], "SOFT+");
    assert!(synthetic_texts(&kept["native_messages"])[0].contains("lossy document, edited"));
    // The row is of the directory, and not of the link, which can lead to another one by the time that a route asks for its session.
    let root = canonical_root(&lossy).to_string_lossy().into_owned();
    assert_eq!(rows_of(&store, "ses").2, [root]);
}

/// A session under Eidnara's own folds that begins with no message.
struct OwnSession(NativeMemory);

impl OwnSession {
    async fn new() -> Self {
        Self::under(default_test_config()).await
    }

    async fn with_budget(memory_budget_tokens: f64) -> Self {
        let config = DaemonConfig {
            memory_budget_tokens,
            ..default_test_config()
        };
        Self::under(config).await
    }

    async fn under(config: DaemonConfig) -> Self {
        let mut memory = NativeMemory::new(config).await;
        memory.rows.clear();
        // Where a test is on the time of a look, it sets one.
        canonical_memory::untime_looks_for_test(&memory.bound.kernel_project);
        Self(memory)
    }

    /// Gives each later look for the session's own statements `time`, or no end.
    fn time_looks(&self, time: Option<Duration>) {
        canonical_memory::set_look_time_for_test(&self.0.bound.kernel_project, time);
    }

    /// What the daemon's log was told of blocks since the last call.
    fn told(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.handler.block_lines.lock().unwrap())
    }

    /// A rule that the user says in turn `turn`.
    fn rule(turn: usize) -> String {
        format!("Every file that turn {turn} begins carries the tag T{turn:03} in its name.")
    }

    /// Turn `turn`, a prompt with its answer, and the pass of the prompt. Where the prompt `says` the rule of the turn, that
    /// is stored behind the turn as the user's statement.
    async fn turn(&mut self, turn: usize, says: bool) -> Value {
        self.say(turn, says);
        let pass = self.pass().await;
        if says {
            self.state(turn, Self::said_in(turn));
        }
        pass
    }

    /// The source of a statement that capture takes from the prompt of turn `turn`.
    fn said_in(turn: usize) -> Value {
        json!({ "session": "ses", "message": format!("{:08x}", 2 * turn - 1) })
    }

    /// The messages of turn `turn`, without a pass and with nothing stored.
    fn say(&mut self, turn: usize, says: bool) {
        let rule = Self::rule(turn);
        let prompt: &str = if says {
            &rule
        } else {
            "Go on with the next step."
        };
        self.say_words(turn, prompt);
    }

    /// Turn `turn` with this prompt.
    fn say_words(&mut self, turn: usize, prompt: &str) {
        let done = "The helper has its new name now. ".repeat(12);
        let message = format!("{:08x}", 2 * turn - 1);
        self.0.rows.extend(pi_rows(&[
            wire_with_role(&message, 1, "user", prompt),
            wire_with_role(&format!("{:08x}", 2 * turn), 2, "assistant", &done),
        ]));
    }

    /// The pass of the messages `rows` alone, with these other fields of its request.
    async fn pass_of(&self, rows: std::ops::Range<usize>, fields: Value) -> Value {
        let native = &self.0.rows[rows];
        let shared: Vec<Arc<Value>> = native.iter().cloned().map(Arc::new).collect();
        let messages = ingress(codec::pi::decode_pi_rows(&shared).unwrap());
        let mut request = native_request("pi", messages, native.to_vec());
        request["usage"] =
            json!({ "current_total_input_tokens": 1_000, "context_limit_tokens": 200_000 });
        let request_fields = request.as_object_mut().unwrap();
        request_fields.remove("base_revision");
        request_fields.extend(fields.as_object().unwrap().clone());
        let pass = call_transform_request_on_channel(&self.0.handler, 7, request).await;
        assert_eq!(pass["status"], "ok", "{pass}");
        pass
    }

    /// Stores the rule of turn `turn` as a statement of the user's that capture took from `source`.
    fn state(&self, turn: usize, source: Value) {
        self.state_words(turn, source, &Self::rule(turn));
    }

    /// Stores `rule` as the statement of turn `turn`.
    fn state_words(&self, turn: usize, source: Value, rule: &str) {
        let scope = self.0.bound.kernel_project.scope_id();
        let (id, revision) = (Self::id(turn), 1_000 + turn as i64);
        self.0.change(&id, |envelope| {
            kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
            let mut spec = statement(&scope, &id, revision);
            spec.payload.summary = format!("User stated: {rule}");
            spec.payload.rationale = source.to_string();
            envelope.insert_decision(spec)?;
            verify_on(envelope, &id, ("assistant", "memory_capture", revision))
        });
    }

    fn id(turn: usize) -> String {
        format!("mem-own-{turn}")
    }

    /// Publishes `summary`, the one with the number `sequence`, of the messages from `start` to `end`.
    fn publish(&self, sequence: i64, (start, end): (usize, usize), last: &str, summary: &str) {
        let segment = stored_comp(sequence, start as i64, end as i64, last, summary);
        (self.0.store)
            .append_history_segments("ses", &[segment])
            .unwrap();
    }

    /// A summary that tells no rule.
    fn summary() -> String {
        "The helpers of these steps were renamed and their tests pass. ".repeat(6)
    }

    fn summarize(&self, sequence: i64, range: (usize, usize)) {
        let last = codec::pi::row_id(&self.0.rows[range.1 - 1]).unwrap();
        self.publish(sequence, range, last, &Self::summary());
    }

    async fn pass(&self) -> Value {
        self.0.pass().await
    }

    /// The memory that a pass reads for the session, without its own statements.
    fn common(&self) -> canonical_memory::CanonicalMemoryRead {
        let (kernel, project) = (&self.0.handler.kernel, &self.0.bound.kernel_project);
        canonical_memory::read_project_memory(kernel, project, "ses", 4_000.0)
    }

    /// Asks that the summaries be served with the next pass.
    async fn flush(&self) {
        let flush = json!({ "method": "session.flush", "session_id": "ses" });
        call_dispatch_request(&self.0.handler, flush).await;
    }

    async fn flushed(&self) -> Value {
        self.flush().await;
        self.pass().await
    }

    /// What the daemon put ahead of the session's own messages, and those.
    fn parts(pass: &Value) -> [String; 2] {
        let output = pass["native_messages"].as_array().unwrap();
        let is_own = |row: &Value| !codec::pi::is_reserved_id(codec::pi::row_id(row).unwrap());
        let (lead, own) = output.split_at(output.iter().position(is_own).unwrap());
        [lead, own].map(|rows| texts("pi", &json!(rows)).concat().concat())
    }

    /// Whether the rule of turn `turn` stands in the block of the memory, and whether it stands in the session's own messages.
    fn shown(pass: &Value, turn: usize) -> (bool, bool) {
        let rule = Self::rule(turn);
        let [lead, own] = Self::parts(pass);
        (is_in_block(&lead, &rule), own.contains(&rule))
    }
}

/// Whether `rule` stands in the block of the memory in `lead`, what the daemon put ahead of the session's own messages. It may
/// stand nowhere else there, and in the block once.
fn is_in_block(lead: &str, rule: &str) -> bool {
    let block = lead.split_once("<project-memory>");
    let block = block.and_then(|(_, rest)| rest.split_once("</project-memory>"));
    let count = block.map_or(0, |(block, _)| block.matches(rule).count());
    assert_eq!(count, lead.matches(rule).count(), "{rule} in {lead}");
    assert!(count <= 1, "{rule} in {lead}");
    count == 1
}

const IN_BLOCK: (bool, bool) = (true, false);
const IN_MESSAGE: (bool, bool) = (false, true);
const NOWHERE: (bool, bool) = (false, false);

/// A long session. In each of its first twenty turns the user states a rule, and in turns 70 and 130 one more. Every
/// twentieth turn a summary of the twenty turns before is published. Each answer has each rule in one place, its message or
/// the block. A fold that takes the message of a rule composes the block anew once, any other one does so where m1 has grown
/// too long, as it did before, and nothing moves until the next one.
#[tokio::test(flavor = "current_thread")]
async fn a_sessions_own_statements_come_into_the_block_with_the_fold_that_takes_their_messages() {
    let mut s = OwnSession::new().await;
    for n in 201..=240 {
        s.state(n, json!({ "session": "another", "message": "m1" }));
    }
    let says = |turn: usize| turn <= 20 || turn == 70 || turn == 130;
    let (mut folds, mut composed) = (0, 0);
    let mut faults = Vec::new();
    eprintln!("turn  said  block  tail  waiting  action  reason");
    for turn in 1..=200_usize {
        s.turn(turn, says(turn)).await;
        if turn < 25 || turn % 20 != 5 {
            continue;
        }
        let through = turn - 5;
        s.summarize(through as i64 / 20, (2 * through - 39, 2 * through));
        let (waiting, folded, again) = (s.pass().await, s.flushed().await, s.pass().await);
        let said: Vec<usize> = (1..=turn).filter(|turn| says(*turn)).collect();
        for (name, pass) in [("first", &waiting), ("folded", &folded), ("next", &again)] {
            let shown = said.iter().map(|turn| OwnSession::shown(pass, *turn));
            let twice_or_lost = shown.filter(|(block, message)| block == message).count();
            if twice_or_lost > 0 {
                faults.push(format!(
                    "turn {turn}, {name}: {twice_or_lost} not in one place"
                ));
            }
        }
        let in_block = said
            .iter()
            .filter(|turn| OwnSession::shown(&folded, **turn) == IN_BLOCK);
        let in_block = in_block.count();
        let of = |pass: &Value| format!("{} {}", pass["action"], pass["materialize_reason"]);
        eprintln!(
            "{turn:>4}  {:>4}  {in_block:>5}  {:>4}  {}  {}",
            said.len(),
            said.len() - in_block,
            of(&waiting),
            of(&folded)
        );
        if in_block != said.len() {
            faults.push(format!(
                "turn {turn}: {in_block} of {} in the block",
                said.len()
            ));
        }
        folds += 1;
        let hard = [&waiting, &folded].map(|pass| usize::from(pass["action"] == "HARD"));
        let hard = hard.iter().sum::<usize>();
        composed += hard;
        let takes_a_rule = (through - 19..=through).any(says);
        let is_long = folded["materialize_reason"] == "pressure_refold";
        if hard != usize::from(takes_a_rule || is_long) {
            faults.push(format!("turn {turn}: composed anew {hard} times"));
        }
        if again["action"] == "HARD"
            || OwnSession::parts(&again)[0] != OwnSession::parts(&folded)[0]
        {
            faults.push(format!(
                "turn {turn}: the next pass has another m0, {}",
                of(&again)
            ));
        }
    }
    eprintln!("{folds} folds, {composed} composed m0 anew");
    assert!(faults.is_empty(), "{faults:#?}");
    // Four of the nine did where no statement of the session came back.
    assert!(folds == 9 && composed <= 4, "{folds} {composed}");
}

/// The block is composed for the request that serves the fold. A statement whose message the user undid is in none until
/// then, as one that was stored behind the summary of its message, and both come with the next fold. A rule that nothing
/// has stored is nowhere behind the fold that takes its message. A fold that is taken back gives the message back, and its
/// statement goes.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_is_left_out_until_a_fold_finds_its_message_gone() {
    let mut s = OwnSession::new().await;
    s.turn(1, true).await;
    s.say(2, true);
    s.turn(3, false).await;
    let before = s.turn(4, false).await;
    s.summarize(1, (1, 4));
    let first = s.flushed().await;
    assert_eq!(OwnSession::shown(&first, 1), IN_BLOCK);
    let unstored = [&before, &first].map(|pass| OwnSession::shown(pass, 2));
    assert_eq!(unstored, [IN_MESSAGE, NOWHERE]);

    s.state(2, OwnSession::said_in(2));
    s.turn(5, true).await;
    let said = s.pass().await;
    assert_eq!(OwnSession::shown(&said, 2), NOWHERE);
    assert_eq!(OwnSession::shown(&said, 5), IN_MESSAGE);
    s.0.rows.truncate(8);
    s.turn(6, false).await;
    let undone = s.turn(7, false).await;
    assert_eq!(OwnSession::shown(&undone, 5), NOWHERE);
    assert_ne!(undone["action"], "HARD");
    s.summarize(2, (5, 10));
    let folded = s.flushed().await;
    for turn in [1, 2, 5] {
        assert_eq!(OwnSession::shown(&folded, turn), IN_BLOCK, "{turn}");
    }

    s.0.rows.truncate(2);
    let back = s.turn(8, false).await;
    assert_eq!(OwnSession::shown(&back, 1), IN_MESSAGE);
    assert_eq!(OwnSession::shown(&back, 5), NOWHERE);
}

/// A block that lists a file gives the minute of another session's statement and none to the session's own statement that a
/// fold brought in: the session knows when it was made.
#[tokio::test(flavor = "current_thread")]
async fn an_own_statement_in_the_block_takes_no_minute_where_a_listed_file_dates_the_others() {
    let s = OwnSession::new().await;
    s.state(99, json!({ "session": "another", "message": "m1" }));
    s.state(1, OwnSession::said_in(1));
    s.0.use_file("another", "docs/release-notes.md", 1_000);
    let canonical_memory::CanonicalMemoryRead::Available(common) = s.common() else {
        panic!("a withheld read");
    };
    // A statement that stands in the block is read again without the time limit of the look for new ones.
    let block = canonical_memory::with_own_statements(
        &s.0.handler.kernel,
        &s.0.bound.kernel_project,
        "ses",
        4_000.0,
        &common,
        &canonical_memory::Stood {
            ids: vec![OwnSession::id(1)],
            lines: Vec::new(),
        },
        None,
    );
    let block = memory_render::render_delivered_memory_block(block.unwrap().rows());
    assert!(block.contains("docs/release-notes.md"), "{block}");
    let of = |turn: usize| {
        let text = format!(": User stated: {}", OwnSession::rule(turn));
        let mut lines = block.lines().filter_map(|line| line.strip_suffix(&text));
        lines.next().unwrap().to_owned()
    };
    assert_eq!(of(1), OwnSession::id(1));
    let opens = format!("{} [", OwnSession::id(99));
    assert!(of(99).starts_with(&opens), "{block}");
    assert!(of(99).ends_with("Z]"), "{block}");
}

/// A statement in the block is read as any other from then on: withdrawn, it goes with the next pass and by one more m0.
#[tokio::test(flavor = "current_thread")]
async fn an_own_statement_in_the_block_goes_when_it_is_withdrawn() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, turn <= 2).await;
    }
    s.summarize(1, (1, 4));
    let folded = s.flushed().await;
    assert_eq!(
        [1, 2].map(|turn| OwnSession::shown(&folded, turn)),
        [IN_BLOCK; 2]
    );
    s.0.change("withdraw", |envelope| {
        envelope.retire_decision(&OwnSession::id(1)).map(drop)
    });
    let next = s.pass().await;
    assert_eq!(next["materialize_reason"], "project_memory_epoch");
    assert_eq!(OwnSession::shown(&next, 1), NOWHERE);
    assert_eq!(OwnSession::shown(&next, 2), IN_BLOCK);
    assert_ne!(s.pass().await["action"], "HARD");
}

/// At the smallest budget a session's own rules had 78 tokens behind a fold ahead of the sentence on a disagreement, which
/// costs 30. A rule of 78 tokens has its line still, one of 79 has none as before, and the block stays in its budget.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_that_the_smallest_block_took_behind_a_fold_still_comes_back() {
    let rule = "Never edit a migration that has been applied; write a new one, and name the ticket in its first line and the table in its second. Tell the owner of the table ahead of the merge and keep the old column for one release as the last outage has taught";
    let tokens = crate::token_cache::cached_estimate_tokens;
    for (rule, costs, comes_back) in [
        (format!("{rule}."), 78, true),
        (format!("{rule} us."), 79, false),
    ] {
        let rule = rule.as_str();
        let line = format!("{}: User stated: {rule}\n", OwnSession::id(1));
        let cost = tokens("<PROJECT_RULES>\n</PROJECT_RULES>\n") + tokens(&line);
        assert_eq!(cost, costs);
        let mut s = OwnSession::under(DaemonConfig {
            memory_budget_tokens: 500.0,
            ..default_test_config()
        })
        .await;
        for n in 201..=240 {
            s.state(n, json!({ "session": "another", "message": "m1" }));
        }
        s.say_words(1, rule);
        s.pass().await;
        s.state_words(1, OwnSession::said_in(1), rule);
        for turn in 2..=4 {
            s.turn(turn, false).await;
        }
        s.summarize(1, (1, 4));
        let [lead, own] = OwnSession::parts(&s.flushed().await);
        assert!(!own.contains(rule), "{own}");
        assert_eq!(is_in_block(&lead, rule), comes_back, "{lead}");
        let block = &lead[lead.find("<project-memory>").unwrap()..];
        let close = "</project-memory>";
        let block = &block[..block.find(close).unwrap() + close.len()];
        assert!(tokens(block) <= 500, "{block}");
    }
}

/// A window at its cap ends early, and the plugin sends the messages behind it as they are. A message that is only not in the
/// window is there, so its statement stays out. One whose message the fold takes joins as in any other window.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_whose_message_follows_the_window_stays_out() {
    let mut s = OwnSession::new().await;
    for turn in 1..=6 {
        s.turn(turn, turn == 1 || turn == 5).await;
    }
    s.summarize(1, (1, 4));
    s.flush().await;
    let capped = s.pass_of(0..8, json!({ "suffix_follows": true })).await;
    assert_eq!(OwnSession::shown(&capped, 1), IN_BLOCK);
    assert_eq!(OwnSession::shown(&capped, 5), NOWHERE);
    let whole = s.pass().await;
    assert_eq!(OwnSession::shown(&whole, 1), IN_BLOCK);
    assert_eq!(OwnSession::shown(&whole, 5), IN_MESSAGE);
}

/// The plugin can name an older summary than the one that the block was composed with. The messages between the two are cut
/// from the window then and not sent. A statement that is stored late, from one of these, joins with the next fold, though a
/// suffix follows the window. One whose message is in no part of the window stays out.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_whose_message_was_cut_from_the_window_joins_with_the_next_fold() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.say(turn, turn == 3);
        s.pass().await;
    }
    s.summarize(1, (1, 4));
    let older = s.flushed().await["boundary"].clone();
    assert_eq!(older["mid"], "00000004");
    s.summarize(2, (5, 6));
    assert_eq!(s.flushed().await["boundary"]["mid"], "00000006");
    s.turn(5, false).await;
    s.turn(6, false).await;
    s.state(3, OwnSession::said_in(3));
    s.state(9, OwnSession::said_in(9));
    s.summarize(3, (7, 8));
    s.flush().await;
    let fields = json!({ "boundary": older, "suffix_follows": true });
    let capped = s.pass_of(3..10, fields).await;
    assert_eq!(capped["boundary"]["mid"], "00000008", "{capped}");
    assert_eq!(OwnSession::shown(&capped, 3), IN_BLOCK);
    assert_eq!(OwnSession::shown(&capped, 9), NOWHERE);
}

/// A window that begins at the last summary, and that other messages follow, shows none from ahead of it. A statement that
/// stands in the block stays there through the next fold.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_in_the_block_stays_through_a_fold_whose_window_does_not_show_its_message() {
    let mut s = OwnSession::new().await;
    for turn in 1..=6 {
        s.turn(turn, turn == 1).await;
    }
    s.summarize(1, (1, 4));
    let first = s.flushed().await;
    assert_eq!(OwnSession::shown(&first, 1), IN_BLOCK);
    s.summarize(2, (5, 8));
    s.flush().await;
    let fields = json!({ "boundary": first["boundary"], "suffix_follows": true });
    let capped = s.pass_of(3..10, fields).await;
    assert_eq!(capped["boundary"]["mid"], "00000008", "{capped}");
    assert_eq!(OwnSession::shown(&capped, 1), IN_BLOCK);
}

/// A row that names the session and no message that can be read is the session's own all the same. It stays out of its block,
/// and another session has it.
#[tokio::test(flavor = "current_thread")]
async fn an_own_statement_that_names_no_message_stays_out() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, false).await;
    }
    s.state(8, json!({ "session": "ses", "message": "" }));
    s.state(9, json!({ "session": "ses", "message": 42 }));
    s.summarize(1, (1, 4));
    let folded = s.flushed().await;
    let shown = [8, 9].map(|turn| OwnSession::shown(&folded, turn));
    assert_eq!(shown, [NOWHERE; 2]);
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let read = |session: &str| {
        let read = canonical_memory::read_project_memory(kernel, project, session, 1e9);
        read.rows()
            .iter()
            .any(|row| row.object_id == OwnSession::id(9))
    };
    assert_eq!(["ses", "another"].map(read), [false, true]);
}

/// A step back takes the second summary away, and the rule that it stood for is sent again and leaves the block. The one
/// whose message the first summary has stays. A rule of another session stands there once all the while.
#[tokio::test(flavor = "current_thread")]
async fn a_statement_that_a_step_back_sends_again_leaves_the_block() {
    let mut s = OwnSession::new().await;
    s.state(9, json!({ "session": "another", "message": "m1" }));
    for turn in 1..=5 {
        s.turn(turn, turn == 1 || turn == 3).await;
    }
    let shown = |pass: &Value| {
        assert_eq!(OwnSession::shown(pass, 9), IN_BLOCK);
        [1, 3].map(|turn| OwnSession::shown(pass, turn))
    };
    s.summarize(1, (1, 4));
    assert_eq!(shown(&s.flushed().await), [IN_BLOCK, IN_MESSAGE]);
    s.summarize(2, (5, 8));
    assert_eq!(shown(&s.flushed().await), [IN_BLOCK; 2]);
    s.0.rows.truncate(6);
    let back = s.turn(6, false).await;
    assert_eq!(back["boundary"]["mid"], "00000004", "{back}");
    assert_eq!(shown(&back), [IN_BLOCK, IN_MESSAGE]);
    // The rule did not change, its id is not kept, and nothing is composed anew for it.
    assert!(!back.to_string().contains("CHANGED_SINCE_STATED"), "{back}");
    let inventory: Value = serde_json::from_str(&s.0.inventory_payload()).unwrap();
    assert_eq!(inventory["own"], json!([OwnSession::id(1)]));
    let again = s.pass().await;
    assert_ne!(again["action"], "HARD", "{again}");
    assert_eq!(again["native_messages"], back["native_messages"]);
}

/// A rule that the user corrects in the same session is there in its new words alone: as a message while that is sent, and
/// behind that in the block. The old words go with the request that follows the correction.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_that_was_corrected_in_its_session_comes_back_in_its_new_words_alone() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, turn == 1).await;
    }
    s.summarize(1, (1, 4));
    assert_eq!(OwnSession::shown(&s.flushed().await, 1), IN_BLOCK);
    s.turn(5, true).await;
    s.0.change("correct", |envelope| {
        envelope.retire_decision(&OwnSession::id(1)).map(drop)
    });
    let shown = |pass: &Value| [1, 5].map(|turn| OwnSession::shown(pass, turn));
    assert_eq!(shown(&s.turn(6, false).await), [NOWHERE, IN_MESSAGE]);
    s.summarize(2, (5, 10));
    assert_eq!(shown(&s.flushed().await), [NOWHERE, IN_BLOCK]);
}

/// What the user left open in this session is no rule: a block heads such lines as work from earlier sessions, and the agent
/// would begin it anew. It stays out, as does what no whole message stands for: an answer to a question, a comment on a line,
/// the line of a command, and a piece of a long text. All of them have a message here that a summary took.
#[tokio::test(flavor = "current_thread")]
async fn work_in_progress_and_the_parts_of_a_message_stay_out_of_their_own_session() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, turn == 1).await;
    }
    let piece = format!("{}:0", sha256_hex(b"00000001"));
    let work = json!({ "session": "ses", "message": "00000001", "source": "memory_capture", "lifetime": "current_work" });
    s.state(5, work);
    let parts = [
        "opencode-question-answer#prt_q#0#0",
        "opencode-line-comment#prt_c",
        "opencode-command-6f2c1b9e-0000-4000-8000-000000000000",
        &piece,
    ];
    for (turn, message) in (6..).zip(parts) {
        s.state(turn, json!({ "session": "ses", "message": message }));
    }
    s.summarize(1, (1, 4));
    let folded = s.flushed().await;
    assert_eq!(OwnSession::shown(&folded, 1), IN_BLOCK);
    for turn in 5..=9 {
        assert_eq!(OwnSession::shown(&folded, turn), NOWHERE, "{turn}");
    }
}

/// More rules than a quarter of the block's budget holds: the newest ones that fit have a line, the block stays in its budget,
/// and the next pass composes nothing anew for those that did not fit.
#[tokio::test(flavor = "current_thread")]
async fn more_own_statements_than_a_quarter_of_the_budget_bring_the_newest_and_move_nothing_later()
{
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, false).await;
    }
    for n in 201..=400 {
        s.state(n, json!({ "session": "another", "message": "m1" }));
    }
    for n in 501..=620 {
        s.state(n, OwnSession::said_in(1));
    }
    let count = |pass: &Value, ids: std::ops::RangeInclusive<usize>| -> Vec<usize> {
        ids.filter(|n| OwnSession::shown(pass, *n) == IN_BLOCK)
            .collect()
    };
    let before = count(&s.pass().await, 201..=400);
    s.summarize(1, (1, 4));
    let folded = s.flushed().await;
    let own = count(&folded, 501..=620);
    assert!(!own.is_empty() && own.len() < 120, "{own:?}");
    assert!(own.iter().copied().eq(621 - own.len()..=620), "{own:?}");
    let others = count(&folded, 201..=400);
    assert!(
        others.len() < before.len() && before.ends_with(&others),
        "{others:?}"
    );
    let [lead, _] = OwnSession::parts(&folded);
    let block = &lead[lead.find("<project-memory>").unwrap()..];
    let tokens = crate::token_cache::cached_estimate_tokens(block);
    let budget = s.0.bound.config.memory_budget_tokens;
    assert!(tokens as f64 <= budget, "{tokens}");
    let is_own = |line: &&str| own.iter().any(|n| line.contains(&OwnSession::rule(*n)));
    let lines: Vec<&str> = block.lines().filter(is_own).collect();
    assert_eq!(lines.len(), own.len());
    let tokens = crate::token_cache::cached_estimate_tokens(&lines.join("\n"));
    assert!(tokens as f64 <= budget / 4.0, "{tokens}");
    let next = s.pass().await;
    assert_ne!(next["action"], "HARD");
    assert_eq!(next["native_messages"], folded["native_messages"]);
}

/// An m0 with statements of the session's own is shorter than 256 KiB. Where it would not be, the fold is served without them,
/// and the passes behind it compose nothing anew.
#[tokio::test(flavor = "current_thread")]
async fn an_own_statement_that_the_store_has_no_room_for_fails_no_fold() {
    const MOST: usize = 256 * 1024 - 1;
    let budget = || json!({ "history_budget_tokens": 1e9 });
    let folded = async |says: bool, length: usize| {
        let mut s = OwnSession::new().await;
        canonical_memory::untime_looks_for_test(&s.0.bound.kernel_project);
        for turn in 1..=4 {
            s.say(turn, says && turn == 1);
        }
        if says {
            s.state(1, OwnSession::said_in(1));
        }
        let told = "The helpers were renamed. ".chars().cycle();
        let told: String = told.take(length - 1).chain(['.']).collect();
        s.publish(1, (1, 4), "00000004", &told);
        let pass = s.pass_of(0..8, budget()).await;
        assert_eq!(pass["boundary"]["mid"], "00000004", "{length}");
        let core = s.0.store.load("ses").unwrap().core;
        let m0 = core.frozen_units.iter().find(|unit| unit.key == "m0");
        let bytes = m0.unwrap().frozen_payload.len();
        (s, pass, bytes)
    };
    let around = folded(false, 1_000).await.2 - 1_000;
    let block = folded(true, 1_000).await.2 - around - 1_000;
    let fits = MOST - around - block;
    let told = |counts: &str| {
        format!("daemon: project memory block of session \"ses\": entries served: {counts}")
    };
    let (s, pass, bytes) = folded(true, fits).await;
    assert_eq!((OwnSession::shown(&pass, 1), bytes), (IN_BLOCK, MOST));
    let counts = "1; left out for room: 0; left out as the session's own statements: 0";
    assert_eq!(s.told(), [told(counts)]);
    for length in [fits + 1, 512 * 1024 - around] {
        let (s, pass, bytes) = folded(true, length).await;
        assert_eq!(OwnSession::shown(&pass, 1), NOWHERE, "{length}");
        assert_eq!(bytes, around + length, "{length}");
        let counts =
            "0; left out for room: 1 (mem-own-1); left out as the session's own statements: 0";
        assert_eq!(s.told(), [told(counts)], "{length}");
        let next = s.pass_of(0..8, budget()).await;
        assert_ne!(next["action"], "HARD", "{length}");
        assert_eq!(next["native_messages"], pass["native_messages"], "{length}");
    }
}

/// A summary that takes the message of a rule, behind an m0 of these lengths. Where m0 stays shorter than 256 KiB with the
/// rule, it is composed anew and has it. Where it does not, the answer is that of the session whose rule nobody stored, m0
/// keeps its bytes, and the summary goes behind it, also where the two are longer in one than the store keeps.
#[tokio::test(flavor = "current_thread")]
async fn a_summary_behind_a_long_m0_goes_the_way_it_goes_without_an_own_statement() {
    let folded = async |is_stored: bool, length: usize| {
        let mut s = OwnSession::new().await;
        for turn in 1..=6 {
            s.say(turn, turn == 3);
        }
        if is_stored {
            s.state(3, OwnSession::said_in(3));
        }
        let told = "The helpers were renamed. ".chars().cycle();
        let told: String = told.take(length - 1).chain(['.']).collect();
        let fields = || json!({ "history_budget_tokens": 1e9 });
        let m0 = |s: &OwnSession| {
            let core = s.0.store.load("ses").unwrap().core;
            let m0 = core.frozen_units.iter().find(|unit| unit.key == "m0");
            m0.unwrap().frozen_payload.clone()
        };
        s.publish(1, (1, 4), "00000004", &told);
        s.pass_of(0..12, fields()).await;
        let before = m0(&s);
        s.summarize(2, (5, 8));
        s.flush().await;
        let pass = s.pass_of(0..12, fields()).await;
        assert_eq!(pass["boundary"]["mid"], "00000008", "{length}");
        (pass, m0(&s) == before, before.len())
    };
    let (short, is_kept, _) = folded(true, 250_000).await;
    assert_eq!((OwnSession::shown(&short, 3), is_kept), (IN_BLOCK, false));
    for length in [262_000, 524_000] {
        let (pass, is_kept, bytes) = folded(true, length).await;
        let (without, ..) = folded(false, length).await;
        assert_eq!(pass["action"], "SOFT", "{length}");
        assert_eq!(OwnSession::shown(&pass, 3), NOWHERE, "{length}");
        assert_eq!(pass["native_messages"], without["native_messages"]);
        assert!(is_kept, "{length}");
        let in_one = bytes + OwnSession::summary().len();
        let is_too_long = in_one > memory_store::MAX_DURABLE_TEXT_BYTES;
        assert_eq!(is_too_long, length == 524_000, "{in_one}");
    }
}

/// What the session said and capture keeps for the search alone takes no place of a rule that has a line in the block: neither
/// what no rule of the store lets into a block, nor what stands under a heading that a block does not have. There are 70 of
/// each here, all newer than the rule, and a read by ids names 64. A rule that had no line yet is found behind them too.
#[tokio::test(flavor = "current_thread")]
async fn an_own_statement_keeps_its_line_behind_many_that_are_for_the_search_alone() {
    let mut s = OwnSession::new().await;
    for turn in 1..=6 {
        s.turn(turn, turn == 1 || turn == 3).await;
    }
    s.summarize(1, (1, 4));
    assert_eq!(OwnSession::shown(&s.flushed().await, 1), IN_BLOCK);
    let scope = s.0.bound.kernel_project.scope_id();
    for turn in 101..=240 {
        let (id, revision) = (OwnSession::id(turn), 1_000 + turn as i64);
        s.0.change(&id, |envelope| {
            let mut spec = statement(&scope, &id, revision);
            spec.payload.summary = format!("User stated: {}", OwnSession::rule(turn));
            spec.payload.rationale = OwnSession::said_in(1).to_string();
            let is_rejected = turn % 2 == 0;
            if is_rejected {
                spec.decision_kind = "REJECTED_APPROACH".to_owned();
            }
            envelope.insert_decision(spec)?;
            let of = ("assistant", "memory_capture", revision);
            if is_rejected {
                verify_on(envelope, &id, of)
            } else {
                Ok(())
            }
        });
    }
    s.summarize(2, (5, 8));
    let folded = s.flushed().await;
    assert_eq!(folded["boundary"]["mid"], "00000008", "{folded}");
    assert_eq!(
        [1, 3].map(|turn| OwnSession::shown(&folded, turn)),
        [IN_BLOCK; 2]
    );
    assert!((101..=240).all(|turn| OwnSession::shown(&folded, turn) == NOWHERE));
}

/// Holds every pooled reader of `kernel` until the answer is called, and for two minutes at most.
fn hold_readers(kernel: &Arc<kernel::KernelStore>) -> impl FnOnce() + 'static + use<> {
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered, held) = std::sync::mpsc::channel();
    let kernel = Arc::clone(kernel);
    let holder = std::thread::spawn(move || {
        kernel.with_readers_held_for_test(|| {
            entered.send(()).unwrap();
            let _ = released.recv_timeout(std::time::Duration::from_secs(120));
        });
    });
    held.recv().unwrap();
    move || {
        drop(release);
        holder.join().unwrap();
    }
}

/// The turns whose rules a block of `common` has behind the look of a fold that sends the message of turn 2, where the rules of
/// the turns `stood` had a line; or the failure of that look.
fn look_for_a_fold(
    s: &OwnSession,
    common: &canonical_memory::CanonicalMemoryRead,
    stood: &[usize],
) -> Result<Vec<usize>, kernel_routes::KernelOutcome> {
    let canonical_memory::CanonicalMemoryRead::Available(common) = common else {
        panic!("{common:?}");
    };
    let stood: Vec<_> = stood.iter().map(|turn| OwnSession::id(*turn)).collect();
    let sent = OwnSession::said_in(2)["message"].clone();
    let found = canonical_memory::with_own_statements(
        &s.0.handler.kernel,
        &s.0.bound.kernel_project,
        "ses",
        4_000.0,
        common,
        &canonical_memory::Stood {
            ids: stood,
            lines: Vec::new(),
        },
        Some(&|_, message| sent != message),
    )?;
    let has = |turn: &usize| {
        let id = OwnSession::id(*turn);
        found.rows().iter().any(|row| row.object_id == id)
    };
    Ok((1..=9).filter(has).collect())
}

/// The look of a fold gets no reader of the store in its time. The rules that stood are read by their ids then, and one whose
/// message is sent goes, as where the look does not fail. With none that stood the look has failed.
#[tokio::test(flavor = "current_thread")]
async fn a_look_that_fails_goes_on_with_the_own_statements_that_stood() {
    let s = OwnSession::new().await;
    (1..=3).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    let common = s.common();
    assert_eq!(look_for_a_fold(&s, &common, &[1, 2]), Ok(vec![1, 3]));
    let late = kernel_routes::KernelOutcome::from(kernel::KernelError::Deadline);
    for (stood, found) in [(&[1, 2][..], Ok(vec![1])), (&[], Err(late))] {
        let give_back = hold_readers(&s.0.kernel);
        // The walk alone has an end. No reader is free for it, so that time is spent on every host.
        s.time_looks(Some(Duration::from_millis(250)));
        let project = s.0.bound.kernel_project.clone();
        canonical_memory::cut_read_for_test("walked", move || {
            give_back();
            canonical_memory::untime_looks_for_test(&project);
        });
        assert_eq!(look_for_a_fold(&s, &common, stood), found);
    }
}

/// How many of the served messages are the user's prompt of turn `turn`, which says its rule.
fn prompts_of(pass: &Value, turn: usize) -> usize {
    let rows = pass["native_messages"].as_array().unwrap().iter();
    let rows = rows.filter(|row| row["message"]["role"] == "user");
    let words = OwnSession::rule(turn);
    rows.filter(|row| {
        texts("pi", &json!([row]))
            .concat()
            .concat()
            .ends_with(&words)
    })
    .count()
}

/// Whether the rule of turn `turn` stands in the block of the memory that the first message holds.
fn is_in_m0(pass: &Value, turn: usize) -> bool {
    let m0 = texts("pi", &json!([pass["native_messages"][0]]));
    is_in_block(&m0.concat().concat(), &OwnSession::rule(turn))
}

/// The user's newest message states a rule, and a summary ends on it, then behind it. The block has the rule each time, and
/// the answer has the message beside the summary. Rejects a block that takes such a message for one that is sent behind the
/// summary, and an answer without it. The look has no time here: a host that is held up gives another block.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_of_the_message_served_beside_a_summary_stands_in_the_block_too() {
    for end in [5, 6] {
        let mut s = OwnSession::new().await;
        canonical_memory::untime_looks_for_test(&s.0.bound.kernel_project);
        for turn in 1..=3 {
            s.turn(turn, turn == 3).await;
        }
        // The answer behind the message is made of the rows that stand where the agent has this tool.
        let pass = || s.pass_of(0..6, json!({ "tool_present": true }));
        pass().await;
        assert_eq!(OwnSession::shown(&pass().await, 3), IN_MESSAGE);
        s.summarize(1, (1, end));
        s.flush().await;
        for pass in [pass().await, pass().await] {
            assert_eq!(pass["boundary"]["mid"], format!("{end:08x}"), "{pass}");
            assert!(is_in_m0(&pass, 3), "{end}: {pass}");
            assert_eq!(prompts_of(&pass, 3), 1, "{end}: {pass}");
        }
    }
}

/// The look of a real fold gets no reader in its time, and the three rules that stand are read by their ids. The one whose
/// message stands behind the summary's end goes. The one whose message is served beside the summary stays, and so does the
/// one whose message the user undid. Only the walk that finds no reader has a time: the walk ahead of it and the read by the
/// ids behind it go on for as long as they take.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_whose_look_fails_drops_the_rule_of_a_message_behind_its_end_alone() {
    use crate::transform::tests::{item, pctx, req};
    let s = OwnSession::new().await;
    let project = s.0.bound.kernel_project.clone();
    canonical_memory::untime_looks_for_test(&project);
    let [beside, behind, undone, unread] = [3, 4, 9, 10];
    let ask = |common: &_, stood: &_, joins: Option<&canonical_memory::MayJoin<'_>>| {
        let project = &s.0.bound.kernel_project;
        let kernel = &s.0.handler.kernel;
        let own = canonical_memory::with_own_statements(
            kernel, project, "ses", 4_000.0, common, stood, joins,
        );
        own.map_or_else(
            canonical_memory::CanonicalMemoryRead::Withheld,
            canonical_memory::CanonicalMemoryRead::Available,
        )
    };
    let turn = |turn: usize, text: &str| {
        let number = 2 * turn as u64;
        let prompt = item(&format!("{:08x}", number - 1), number - 1, text);
        let mut answer = item(&format!("{number:08x}"), number, "Done.");
        answer.ck.role = "assistant".to_owned();
        [prompt, answer]
    };
    let pass = |messages: Vec<wire::IngressMessage>| {
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.project_memory = Some(s.common());
        ctx.own_statements = Some(&ask);
        crate::transform::transform(&s.0.store, &req("ses", "cfg", messages), &ctx).unwrap()
    };
    let in_block = |pass: &crate::transform::TransformResponse, turn: usize| {
        let m0 = pass.messages()[0]
            .content()
            .iter()
            .find_map(|block| match block.kind() {
                wire::BlockKind::Text { text } => Some(text.as_str()),
                _ => None,
            });
        is_in_block(m0.unwrap(), &OwnSession::rule(turn))
    };

    // Each has a line behind the first summary, since no message of these turns is there yet.
    for turn in [beside, behind, undone] {
        s.state(turn, OwnSession::said_in(turn));
    }
    let mut messages = [turn(1, "Begin."), turn(2, "Go on.")].concat();
    s.publish(1, (1, 3), "00000003", &OwnSession::summary());
    let first = pass(messages.clone());
    assert_eq!(
        [beside, behind, undone].map(|turn| in_block(&first, turn)),
        [true; 3]
    );

    // The user sent nothing of the last message, so the one ahead of it is the newest that she typed.
    s.state(unread, OwnSession::said_in(unread));
    let reminder = "<system-reminder>The list has a new line.</system-reminder>";
    messages.extend(turn(beside, &OwnSession::rule(beside)));
    messages.extend(turn(behind, reminder));
    s.publish(2, (4, 5), "00000005", &OwnSession::summary());
    s.0.store.arm_soft_refresh("ses").unwrap();
    // The look at the lines that stand comes ahead of the fold's own, whose walk finds no reader until it has ended.
    let kernel = Arc::clone(&s.0.kernel);
    canonical_memory::cut_read_for_test("own rows", move || {
        canonical_memory::time_looks_for_test(&project);
        let give_back = hold_readers(&kernel);
        // The cut comes ahead of the time that the read by the ids is given.
        canonical_memory::cut_read_for_test("walked", move || {
            give_back();
            canonical_memory::untime_looks_for_test(&project);
        });
    });
    let folded = pass(messages);
    assert_eq!(folded.boundary_id, "00000005#0");
    let shown = [beside, behind, undone, unread].map(|turn| in_block(&folded, turn));
    // The walk alone would find the line of the last one.
    assert_eq!(shown, [true, false, true, false]);
    let kept = serde_json::to_string(&folded.messages()[1..]).unwrap();
    assert_eq!(kept.matches(&OwnSession::rule(beside)).count(), 1, "{kept}");
}

/// The reads of what the look found end by its time as well: those by the ids, and the one of a fact that contests a rule. The
/// rule is contested where that one is meant alone, since it would end the look in the place of the others.
#[tokio::test(flavor = "current_thread")]
async fn the_reads_behind_a_look_for_own_statements_end_by_its_time() {
    let minute = Duration::from_secs(60);
    for (point, is_contested) in [("walked", false), ("own rows", true)] {
        let s = OwnSession::new().await;
        s.state(9, json!({ "session": "another", "message": "m1" }));
        let mut said = OwnSession::said_in(1);
        if is_contested {
            said["contested_by"] = json!({ "memory": OwnSession::id(9), "stated_seq": 1 });
        }
        s.state(1, said);
        let common = s.common();
        assert_eq!(look_for_a_fold(&s, &common, &[]), Ok(vec![1, 9]));
        let (kernel, (held, is_held)) = (Arc::clone(&s.0.kernel), std::sync::mpsc::channel());
        s.time_looks(Some(minute));
        let project = s.0.bound.kernel_project.clone();
        canonical_memory::cut_read_for_test(point, move || {
            held.send((hold_readers(&kernel), std::time::Instant::now()))
                .unwrap();
            // The reads ahead have a minute, and the one behind the cut has no time left on any host.
            canonical_memory::set_look_time_for_test(&project, Some(Duration::ZERO));
        });
        let found = look_for_a_fold(&s, &common, &[]);
        let late = kernel_routes::KernelOutcome::from(kernel::KernelError::Deadline);
        assert_eq!(found, Err(late), "{point}");
        let (give_back, cut) = is_held.try_recv().expect("the look reaches its cut");
        assert!(
            cut.elapsed() < minute,
            "{point}: the read behind the cut hangs"
        );
        give_back();
    }
}

/// A session's own statement stands in no block of its own, and yet it is one of those that a new session's block has no
/// room for: the user looks at the list in the session in which he stated it.
#[tokio::test(flavor = "current_thread")]
async fn an_own_statement_is_among_those_that_a_new_session_has_no_room_for() {
    let s = OwnSession::new().await;
    for turn in [1, 2] {
        s.state(turn, OwnSession::said_in(turn));
    }
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let left_out = |budget: f64| {
        let handle = crate::memory_render::RowHandle::ObjectId;
        let left_out = canonical_memory::without_room(kernel, project, budget, handle);
        left_out.unwrap().1
    };
    assert_eq!(left_out(4_000.0), Vec::<String>::new());
    assert_eq!(left_out(1.0), [2, 1].map(OwnSession::id));
    // A request that has ended ends the read behind it.
    let over = kernel::applicability::EvalBudget::unbounded();
    over.cancel();
    let handle = crate::memory_render::RowHandle::ObjectId;
    let fit = || canonical_memory::without_room(kernel, project, 1.0, handle);
    assert_eq!(kernel::reads_within(&over, fit), None);
    assert!(fit().is_some());
}

/// What finds no room is told where the next session is given a block, and where all of its memories were read. Nobody is
/// told of the room in a block that no session gets, and a read that was cut short judged some of the memories alone. The
/// files say what the next session gets, and the route of the one that asks was opened with other words.
#[tokio::test(flavor = "current_thread")]
async fn the_room_of_a_block_is_told_where_there_is_one_and_all_of_it_was_read() {
    for (memory_auto_inject, rows, told) in [
        (true, 8, json!(["mem-b", "mem-a"])),
        (false, 8, Value::Null),
        (true, 1, Value::Null),
    ] {
        let loaded = DaemonConfig {
            memory_auto_inject,
            memory_budget_tokens: 1.0,
            ..default_test_config()
        };
        let s = NativeMemory::loading(loaded, default_test_config()).await;
        s.write("mem-a", "Use tabs.");
        s.write("mem-b", "Run clippy.");
        canonical_memory::cap_reads_for_test(&s.bound.kernel_project, (rows, 1 << 20));
        let root = &s.bound.project_root;
        let mut request = kernel_route_fixtures::read_request(root, "ses", "explicit_search", None);
        request["block_room"] = json!(true);
        let page = call_dispatch_request(&s.handler, request).await;
        assert_eq!(page["state"]["kind"], "available", "{page}");
        assert_eq!(
            page["block_left_out"], told,
            "{memory_auto_inject} {rows}: {page}"
        );
    }
}

/// The ids that a block of one token leaves out: each that the store holds, or none where that is not told.
fn left_out_of_the_least_block(
    s: &NativeMemory,
    handle: crate::memory_render::RowHandle,
) -> Option<Vec<String>> {
    let (kernel, project) = (&s.handler.kernel, &s.bound.kernel_project);
    canonical_memory::without_room(kernel, project, 1.0, handle).map(|(_, ids)| ids)
}

/// The files and the documents of a project take a part of its block. Where their records were cut short, or the history
/// of a document gives no answer, nobody is told of the room.
#[tokio::test(flavor = "current_thread")]
async fn the_room_of_a_block_is_told_where_its_files_and_documents_were_read_whole() {
    use named_files::change_fixtures::repository_at;
    use rustix::fs::{CWD, Mode, mkfifoat};

    let s = NativeMemory::new(default_test_config()).await;
    s.write("mem-a", "Use tabs.");
    let (project, root) = (&s.bound.kernel_project, s.bound.kernel_project.root());
    for path in ["a.rs", "b.rs"] {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        named_files::record(&s.kernel, project, "s1", path, 1, deadline).unwrap();
    }
    let handle = crate::memory_render::RowHandle::ObjectId;
    let told = || left_out_of_the_least_block(&s, handle);
    let whole = Some(vec!["mem-a".to_owned()]);
    let files = canonical_memory::Capped::NamedFiles;
    for (rows, expected) in [(2, &whole), (1, &None)] {
        canonical_memory::cap_for_test(files, project, (rows, 1 << 20));
        assert_eq!(&told(), expected, "{rows}");
    }
    canonical_memory::cap_for_test(files, project, (2, 1 << 20));

    std::fs::write(root.join("NOTES.md"), "Notes.\n").unwrap();
    repository_at(root);
    std::fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    // A read of the history that a loaded host delays past its time is asked again.
    assert_eq!((0..20).find_map(|_| told()), whole.clone());
    // The branch is a pipe that nobody writes, so the read of the history ends with its time.
    let branch = root.join(".git/refs/heads/main");
    mkfifoat(CWD, branch, Mode::RUSR | Mode::WUSR).unwrap();
    assert_eq!(told(), None);
}

/// The ids are told whole or not at all. Open work has caps of its own, so there can be more memories than a page has rows.
#[tokio::test(flavor = "current_thread")]
async fn more_memories_without_room_than_a_page_has_rows_are_not_told() {
    let s = OwnSession::new().await;
    let handle = crate::memory_render::RowHandle::ObjectId;
    let told = || left_out_of_the_least_block(&s.0, handle).map(|ids| ids.len());
    canonical_memory::cap_reads_for_test(&s.0.bound.kernel_project, (4, 1 << 20));
    (1..=4).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    assert_eq!(told(), Some(4));
    let mut work = OwnSession::said_in(5);
    work["lifetime"] = json!("current_work");
    s.state(5, work);
    assert_eq!(told(), None);
}

/// A numbered block serves 512 KiB of ids at most. The memories whose ids it passes over find no room in it either.
#[tokio::test(flavor = "current_thread")]
async fn the_ids_that_a_numbered_block_cannot_serve_are_among_those_without_room() {
    let s = NativeMemory::new(default_test_config()).await;
    s.write("mem-a", "Use tabs.");
    let scope = s.bound.kernel_project.scope_id();
    let ids: Vec<String> = (0..1_100).map(|n| format!("mem-{n:0508}")).collect();
    for ids in ids.chunks(100) {
        s.change(&ids[0][500..], |envelope| {
            ids.iter().try_for_each(|id| {
                let revision = 1_000 + id[4..].parse::<i64>().unwrap();
                envelope.insert_decision(statement(&scope, id, revision))?;
                verify_on(envelope, id, ("assistant", "memory_capture", revision))
            })
        });
    }
    let handle = crate::memory_render::RowHandle::Number;
    let mut told = left_out_of_the_least_block(&s, handle).unwrap();
    told.sort();
    assert_eq!(told, [ids, vec!["mem-a".to_owned()]].concat());
}

/// A block with room for some short entries, beside a long one and one that the session stated. The log tells of it once. A pass
/// that keeps the block tells nothing, though a read shows one more entry by then. Where another entry goes, the block is
/// composed anew, and that is told, though each count is as before.
#[tokio::test(flavor = "current_thread")]
async fn the_log_tells_a_composition_once_with_what_it_left_out_and_why() {
    let config = DaemonConfig {
        memory_budget_tokens: 200.0,
        ..native_config_with_a_live_chain()
    };
    let mut s = OwnSession(NativeMemory::new(config).await);
    s.0.rows.clear();
    let another = || json!({ "session": "another", "message": "m1" });
    s.state(201, another());
    s.state(202, another());
    let long = "Each long rule names the module that it is for. ".repeat(40);
    s.0.write("mem-long", &long);
    s.say(1, true);
    s.state(1, OwnSession::said_in(1));
    let first = s.pass().await;
    let line = "daemon: project memory block of session \"ses\": entries served: 2; left out for room: 1 (mem-long); \
                left out as the session's own statements: 1 (mem-own-1)";
    assert_eq!(s.told(), [line]);

    s.state(203, another());
    let kept = s.turn(2, false).await;
    assert_eq!(kept["committed"], true, "{kept}");
    assert_eq!(OwnSession::parts(&kept)[0], OwnSession::parts(&first)[0]);
    assert_eq!(s.told(), [""; 0]);

    s.0.change("withdraw", |envelope| {
        envelope.retire_decision(&OwnSession::id(201)).map(drop)
    });
    let next = s.pass().await;
    let shown = [201, 202, 203].map(|turn| OwnSession::shown(&next, turn));
    assert_eq!(shown, [NOWHERE, IN_BLOCK, IN_BLOCK]);
    assert_eq!(s.told(), [line]);
    s.pass().await;
    assert_eq!(s.told(), [""; 0]);
}

/// A statement that came back behind a summary is served. One whose message is still sent, and open work, are the session's
/// own. One that no block could hold is in no count: the session said it, and it is for the search alone.
#[tokio::test(flavor = "current_thread")]
async fn the_log_counts_an_own_statement_where_it_stands() {
    let mut s = OwnSession::new().await;
    canonical_memory::untime_looks_for_test(&s.0.bound.kernel_project);
    for turn in 1..=4 {
        s.say(turn, turn == 1 || turn == 3);
    }
    s.state(1, OwnSession::said_in(1));
    s.state(3, OwnSession::said_in(3));
    let mut work = OwnSession::said_in(1);
    work["lifetime"] = json!("current_work");
    s.state(5, work);
    let scope = s.0.bound.kernel_project.scope_id();
    for (turn, kind) in [(6, "PROJECT_RULES"), (7, "REJECTED_APPROACH")] {
        let (id, revision) = (OwnSession::id(turn), 1_000 + turn as i64);
        s.0.change(&id, |envelope| {
            let mut spec = statement(&scope, &id, revision);
            spec.payload.rationale = OwnSession::said_in(1).to_string();
            spec.decision_kind = kind.to_owned();
            envelope.insert_decision(spec)?;
            // Without an observation the one of the block's category is labeled, and no block shows it.
            if kind == "PROJECT_RULES" {
                return Ok(());
            }
            verify_on(envelope, &id, ("assistant", "memory_capture", revision))
        });
    }
    s.pass().await;
    let line = |served: usize, own: &str| {
        format!(
            "daemon: project memory block of session \"ses\": entries served: {served}; left out for room: 0; \
             left out as the session's own statements: {own}"
        )
    };
    assert_eq!(s.told(), [line(0, "3 (mem-own-3, mem-own-1, mem-own-5)")]);
    s.summarize(1, (1, 4));
    let folded = s.flushed().await;
    assert_eq!(OwnSession::shown(&folded, 1), IN_BLOCK);
    assert_eq!(s.told(), [line(1, "2 (mem-own-3, mem-own-5)")]);
}

/// The names of a reason follow the block's order. A rule stands ahead of one that is judged an episode, and both ahead of
/// open work: a rule that is older than all of it is named first.
#[tokio::test(flavor = "current_thread")]
async fn the_log_names_the_rules_of_a_session_ahead_of_its_open_work() {
    let mut s = OwnSession::new().await;
    s.say(1, true);
    s.state(1, OwnSession::said_in(1));
    s.state(2, OwnSession::said_in(1));
    let episode = (OwnSession::id(2), block_order::Mark::Episode);
    let deadline = Instant::now() + Duration::from_secs(5);
    let project = &s.0.bound.kernel_project;
    block_order::record(&s.0.kernel, project, &[episode], "test/model", deadline).unwrap();
    let mut work = OwnSession::said_in(1);
    work["lifetime"] = json!("current_work");
    (101..=124).for_each(|turn| s.state(turn, work.clone()));
    s.pass().await;
    let named: Vec<_> = (103..=124).rev().map(OwnSession::id).collect();
    let end = format!(
        "left out as the session's own statements: 26 (mem-own-1, mem-own-2, {} and 2 more)",
        named.join(", ")
    );
    let told = s.told();
    assert!(told.len() == 1 && told[0].ends_with(&end), "{told:?}");
}

/// Two statements of the session behind a summary with which m0 is too long for either: one that its quarter of the budget
/// holds and one that it does not. The block goes without both, and neither found room.
#[tokio::test(flavor = "current_thread")]
async fn own_statements_that_m0_has_no_room_for_are_told_as_left_out_for_room() {
    let mut s = OwnSession::new().await;
    canonical_memory::untime_looks_for_test(&s.0.bound.kernel_project);
    for turn in 1..=4 {
        s.say(turn, turn == 1);
    }
    s.state(1, OwnSession::said_in(1));
    let scope = s.0.bound.kernel_project.scope_id();
    s.0.change("long", |envelope| {
        let mut spec = statement(&scope, "mem-long", 2_000);
        spec.payload.summary = "Each long rule names its module. ".repeat(300);
        spec.payload.rationale = OwnSession::said_in(1).to_string();
        envelope.insert_decision(spec)?;
        verify_on(envelope, "mem-long", ("assistant", "memory_capture", 2_000))
    });
    let told = "The helpers were renamed. ".repeat(20_000);
    s.publish(1, (1, 4), "00000004", told.trim_end());
    let fields = json!({ "history_budget_tokens": 1e9 });
    let pass = s.pass_of(0..8, fields).await;
    assert_eq!(pass["boundary"]["mid"], "00000004");
    assert_eq!(OwnSession::shown(&pass, 1), NOWHERE);
    let line = "daemon: project memory block of session \"ses\": entries served: 0; \
                left out for room: 2 (mem-long, mem-own-1); left out as the session's own statements: 0";
    assert_eq!(s.told(), [line]);
}

/// A statement of the session that its quarter of the budget does not hold was taken up for the block and found no room, also
/// where it was the only one and the block has none of them.
#[tokio::test(flavor = "current_thread")]
async fn an_own_statement_past_its_quarter_is_told_as_left_out_for_room() {
    let mut s = OwnSession::with_budget(120.0).await;
    canonical_memory::untime_looks_for_test(&s.0.bound.kernel_project);
    s.state(201, json!({ "session": "another", "message": "m1" }));
    for turn in 1..=4 {
        s.say(turn, turn == 1);
    }
    s.state(1, OwnSession::said_in(1));
    s.pass().await;
    let line = |room: &str, own: &str| {
        format!(
            "daemon: project memory block of session \"ses\": entries served: 1; left out for room: {room}; \
             left out as the session's own statements: {own}"
        )
    };
    assert_eq!(s.told(), [line("0", "1 (mem-own-1)")]);
    s.summarize(1, (1, 4));
    assert_eq!(OwnSession::shown(&s.flushed().await, 1), NOWHERE);
    assert_eq!(s.told(), [line("1 (mem-own-1)", "0")]);
}

/// A host chooses the id of a session and can choose that of an entry. Neither ends the line or reads as another field of it,
/// and the line has no word of an entry, no name and no digest of the reader.
#[tokio::test(flavor = "current_thread")]
async fn the_line_of_a_block_has_ids_and_counts_and_no_other_word() {
    let session = "s\n\": entries served: 9; left out for room: 9";
    let s = NativeMemory::new(default_test_config()).await;
    s.write("mem-a", "Use tabs.");
    let bound = SessionBinding {
        principal: Some("Alice Example".to_owned()),
        session: session.to_owned(),
        config: DaemonConfig {
            memory_budget_tokens: 100.0,
            ..default_test_config()
        },
        ..s.bound.clone()
    };
    let long = "Each long rule names the module that it is for. ".repeat(40);
    s.write("mem 9)\n; entries served: 9", &long);
    s.handler.bind_route(test_route(8), bound);
    let shared: Vec<Arc<Value>> = s.rows.iter().cloned().map(Arc::new).collect();
    let messages = ingress(codec::pi::decode_pi_rows(&shared).unwrap());
    let mut request = native_request("pi", messages, s.rows.clone());
    request.as_object_mut().unwrap().remove("base_revision");
    request["session_id"] = json!(session);
    let pass = call_transform_request_on_channel(&s.handler, 8, request).await;
    assert_eq!(pass["status"], "ok", "{pass}");
    let line = r#"daemon: project memory block of session "s\n\": entries served: 9; left out for room: 9": entries served: 1; left out for room: 1 ("mem 9) ; entries served: 9"); left out as the session's own statements: 0"#;
    assert_eq!(*s.handler.block_lines.lock().unwrap(), [line]);
}

/// One session id on four routes: of a project, of two principals in it, and of another project. Each block is empty, so only
/// the reader tells them apart. Each is told once, and not again as the session comes back to a route. Both principals hold
/// a mark of the session on the project's root, a state in which the rule on a route's principal serves the session to
/// both of them there (Section 7.2 of the wire document). A session with no mark on any root is served to both as well,
/// until the first accepted pass of one of them marks it.
#[tokio::test(flavor = "current_thread")]
async fn a_composition_is_told_once_to_each_reader_of_a_session_id() {
    let s = NativeMemory::new(native_config_with_a_live_chain()).await;
    for term in [ALICES_TERM, BOBS_TERM] {
        store_mark(&s.store, &s.bound.project_root, term);
    }
    let other = s._dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    bind_project(&s.handler, &other, 8, native_config_with_a_live_chain());
    let principal = SessionBinding {
        principal: Some("alice".to_owned()),
        ..s.bound.clone()
    };
    let bob = SessionBinding {
        principal: Some("bob".to_owned()),
        ..s.bound.clone()
    };
    s.handler.bind_route(test_route(9), principal);
    s.handler.bind_route(test_route(10), bob);
    let mut told = Vec::new();
    for channel in [7, 8, 9, 10, 7, 8, 9, 10] {
        let pass = serve_on(&s.handler, channel, &s.rows, (1_000, 200_000)).await;
        assert_eq!(pass["action"], "HARD", "{channel}: {pass}");
        told.push(s.handler.block_lines.lock().unwrap().len());
    }
    assert_eq!(told, [1, 2, 3, 4, 4, 4, 4, 4]);
}

/// One session id on the routes of a project, of a principal in it and of another project. The principal has a statement of
/// that session and an entry too long for the block, and so has the other project. Each line has the ids and the counts of its
/// own reader alone.
#[tokio::test(flavor = "current_thread")]
async fn a_line_names_no_entry_of_another_reader() {
    let config = DaemonConfig {
        memory_budget_tokens: 100.0,
        ..native_config_with_a_live_chain()
    };
    let s = NativeMemory::new(config.clone()).await;
    let other = s._dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    let elsewhere = bind_project(&s.handler, &other, 8, config);
    let alice = SessionBinding {
        principal: Some("alice".to_owned()),
        ..s.bound.clone()
    };
    s.handler.bind_route(test_route(9), alice.clone());
    s.write("mem-shared", "Use tabs.");
    s.change("her-scope", |envelope| {
        let (mut ready, mut domains, mut refused) = ([false; 2], HashSet::new(), None);
        kernel_routes::commit::decision_scope(
            envelope,
            &alice.reader(),
            true,
            &mut ready,
            &mut domains,
            &mut refused,
        )
        .map(drop)
    });
    let readers = [
        ("hers", alice.reader().reader_id()),
        ("theirs", elsewhere.kernel_project.scope_id()),
    ];
    for (at, (whose, scope)) in readers.iter().enumerate() {
        for (kind, text) in [("said", 1), ("long", 40)] {
            let (id, revision) = (format!("{kind}-{whose}"), 2_000 + at as i64 * 10 + text);
            s.change(&id, |envelope| {
                let mut spec = statement(scope, &id, revision);
                spec.payload.summary = "Each long rule names the module. ".repeat(text as usize);
                let session = if kind == "said" { "ses" } else { "another" };
                spec.payload.rationale = json!({ "session": session, "message": "m1" }).to_string();
                envelope.insert_decision(spec)?;
                verify_on(envelope, &id, ("assistant", "memory_capture", revision))
            });
        }
    }
    for (channel, counts) in [
        (7, ["1", "0", "0"]),
        (8, ["0", "1 (long-theirs)", "1 (said-theirs)"]),
        (9, ["1", "1 (long-hers)", "1 (said-hers)"]),
    ] {
        serve_on(&s.handler, channel, &s.rows, (1_000, 200_000)).await;
        let [served, room, own] = counts;
        let line = format!(
            "daemon: project memory block of session \"ses\": entries served: {served}; \
             left out for room: {room}; left out as the session's own statements: {own}"
        );
        let told = std::mem::take(&mut *s.handler.block_lines.lock().unwrap());
        assert_eq!(told, [line], "{channel}");
    }
}

/// The daemon's log is the standard error of its process, so the line is read from a child of this test binary. Two passes with
/// one block give one line.
#[tokio::test(flavor = "current_thread")]
async fn a_composition_stands_in_the_log_of_the_process_once() {
    const CHILD: &str = "EIDNARA_TEST_BLOCK_LOG_CHILD";
    const END: &str = "end of the child's reports";
    if std::env::var_os(CHILD).is_some() {
        // The bound of the child: its parent reads until the last report below or the end of the child.
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(60));
            std::process::exit(1);
        });
        let s = NativeMemory::new(default_test_config()).await;
        s.write("mem-a", "Use tabs.");
        s.pass().await;
        s.pass().await;
        // The writer's queue keeps order. The process stays until its parent has read this one: an exit drops what is
        // still queued.
        host_runtime::reportln!("{END}");
        std::io::stdin().read_line(&mut String::new()).unwrap();
        return;
    }
    // libtest names tests without the crate segment that `module_path!` includes.
    let (_, module) = module_path!().split_once("::").unwrap();
    let name = stringify!(a_composition_stands_in_the_log_of_the_process_once);
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
        .env(CHILD, "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut logged = String::new();
    while !logged.ends_with(&format!("{END}\n")) {
        if std::io::BufRead::read_line(&mut log, &mut logged).unwrap() == 0 {
            break;
        }
    }
    // `wait_with_output` closes the child's standard input first.
    let child = child.wait_with_output().unwrap();
    assert!(child.status.success(), "{logged}");
    let of_blocks = logged.lines().filter(|line| line.contains("memory block"));
    let line = "daemon: project memory block of session \"ses\": entries served: 1; left out for room: 0; \
                left out as the session's own statements: 0";
    assert!(
        matches!(of_blocks.collect::<Vec<_>>()[..], [one] if one.ends_with(line)),
        "{logged}"
    );
}

/// Two entries, two named files and a read of one row: the second entry is in no count, and the line says that there can be
/// more. A file has a line in the block and is no entry, and where the records of the files alone were cut short the read of
/// the entries is whole.
#[tokio::test(flavor = "current_thread")]
async fn the_log_says_that_a_read_stopped_at_its_bound() {
    use canonical_memory::Capped::{Facts, NamedFiles};
    let stopped = "; the read stopped at its bound";
    for (part, rows, served, end) in [
        (Facts, 1, 1, stopped),
        (Facts, 2, 2, ""),
        (NamedFiles, 1, 2, ""),
    ] {
        let s = NativeMemory::new(default_test_config()).await;
        s.write("mem-a", "Use tabs.");
        s.write("mem-b", "Run clippy.");
        s.use_file("another", "docs/notes.md", 1_000);
        s.use_file("a-third", "docs/plan.md", 2_000);
        canonical_memory::cap_for_test(part, &s.bound.kernel_project, (rows, 1 << 20));
        assert!(s.m0().await.1.contains("docs/plan.md"));
        let line = format!(
            "daemon: project memory block of session \"ses\": entries served: {served}; left out for room: 0; \
             left out as the session's own statements: 0{end}"
        );
        assert_eq!(*s.handler.block_lines.lock().unwrap(), [line]);
    }
}

#[path = "own_rule_changes_tests.rs"]
mod own_rule_changes;

/// A request with a native `window` behind the summary that ends on `boundary`, and the message `ahead` of it.
fn request_behind(
    profile: &str,
    boundary: &Value,
    window: &[Value],
    ahead: Option<Value>,
) -> Value {
    let mut request = request_with_usage(Vec::new(), 1_000, 50_000);
    let body = request.as_object_mut().unwrap();
    body.remove("messages");
    body.insert("serializer_profile".to_string(), json!(profile));
    body.insert("boundary".to_string(), boundary.clone());
    body.insert("native_messages".to_string(), json!(window));
    body.extend(ahead.map(|row| ("message_ahead".to_string(), row)));
    request
}

/// A summary took the message typed last, and the window begins behind it. Rejects a daemon that reads nothing of the
/// row that the request brings, one that takes a row of another message for it, and one that serves a row which its
/// window would refuse.
#[tokio::test(flavor = "current_thread")]
async fn a_request_brings_the_message_ahead_of_its_window_as_it_is_now() {
    const TYPED: &str = "Sort the pears.";
    const EDITED: &str = "Sort nothing.";
    for profile in ["pi", "opencode-aisdk"] {
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::new(ProducerState::default()), default_test_config());
        let rows = |typed: &str| {
            let messages = [
                wire_with_role("m1", 1, "user", "Which fruit is in the cellar?"),
                wire_with_role("m2", 2, "assistant", "Pears."),
                wire_with_role("m3", 3, "user", typed),
                wire_with_role("m4", 4, "assistant", "Sorted."),
                wire_with_role("m5", 5, "assistant", "And done."),
            ];
            match profile {
                "pi" => pi_rows(&messages),
                _ => opencode_messages(&messages),
            }
        };
        store
            .replace_history_segments("ses", &[stored_comp(1, 1, 4, "m4", "The summary.")])
            .unwrap();
        let typed = rows(TYPED);
        let request = request_behind(profile, &Value::Null, &typed, None);
        let rendered = call_transform_request(&handler, request).await;
        let boundary = json!({ "mid": "m4", "sequence": 1 });
        assert_eq!(rendered["boundary"], boundary, "{rendered}");
        let edited = rows(EDITED).swap_remove(2);
        for (ahead, expected) in [
            (Some(typed[2].clone()), TYPED),
            (Some(edited), EDITED),
            (Some(rows(EDITED).swap_remove(0)), "no message of this one"),
        ] {
            let request = request_behind(profile, &boundary, &typed[3..], ahead);
            let answer = call_transform_request(&handler, request).await;
            let array = answer["native_messages"].as_array().expect("an array");
            let holds = |words: &str| {
                let texts = array
                    .iter()
                    .map(|row| row.to_string().matches(words).count());
                texts.sum::<usize>()
            };
            assert_eq!(holds(EDITED), usize::from(expected == EDITED), "{answer}");
            let stored = expected == TYPED || (expected != EDITED && profile != "pi");
            assert_eq!(holds(TYPED), usize::from(stored), "{answer}");
            assert_eq!(array.last().unwrap().to_string(), typed[4].to_string());
        }
        if profile == "pi" {
            let refused = json!({ "id": "m3", "message": { "role": "system", "content": "no" } });
            let request = request_behind(profile, &boundary, &typed[3..], Some(refused));
            let outcome = handler
                .handle_transform_applied_for_test(test_route(7), request)
                .await;
            assert!(
                matches!(&outcome, PreparedOutcome::Error { code, .. } if code == "invalid_params"),
                "{outcome:?}"
            );
        }
    }
}

/// OpenCode's own lines are put back into the answer. The message that the summary ends on is none of them, though an
/// edit has left it all synthetic. Rejects a daemon that puts it back beside the summary, and one that loses a line.
#[tokio::test(flavor = "current_thread")]
async fn a_covered_message_that_an_edit_made_synthetic_is_not_put_back_as_a_line() {
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let row = |id: &str, text: &str, synthetic: bool| {
        json!({
            "info": { "id": id, "role": "user", "sessionID": "ses" },
            "parts": [{ "type": "text", "text": text, "synthetic": synthetic }],
        })
    };
    let mut window = vec![
        row("m1", "Sort the pears.", false),
        row("line", "The user ran a command.", true),
        row("m2", "And the plums.", false),
    ];
    store
        .replace_history_segments("ses", &[stored_comp(1, 1, 1, "m1", "The summary.")])
        .unwrap();
    let profile = "opencode-aisdk";
    let request = request_behind(profile, &Value::Null, &window, None);
    let rendered = call_transform_request(&handler, request).await;
    let boundary = json!({ "mid": "m1", "sequence": 1 });
    assert_eq!(rendered["boundary"], boundary, "{rendered}");
    window[0] = row("m1", "A plugin wrote this.", true);
    let request = request_behind(profile, &boundary, &window, None);
    let answer = call_transform_request(&handler, request).await;
    let array = answer["native_messages"].to_string();
    assert!(array.contains("The summary."), "{array}");
    assert!(!array.contains("A plugin wrote this."), "{array}");
    assert!(array.contains("The user ran a command."), "{array}");
    assert!(array.contains("And the plums."), "{array}");
}
