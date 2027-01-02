//! The transform window at the handler seam against a real store: wire admissibility (WP-P24),
//! a duplicate id inside the window (WP-P01), one pass per resolution outcome with its
//! resolution, ordinals, cut, output, and durable effects (WP-P02, WP-P03, WP-P05), the reset of
//! a revert before the first anchor (spec D10), and the interrupted revert under an injected CAS
//! conflict and a panic plus reopen.

use super::recorded_goldens::call;
use super::*;
use crate::transform::install_transform_attempt_hook;
use crate::window_coverage::Resolution;

#[path = "fold_cells.rs"]
mod fold_cells;

#[path = "confirmed_roads.rs"]
mod confirmed_roads;

thread_local! {
    /// The session this test thread drives; the interrupted-revert tests take their own, since
    /// the transform attempt hook is keyed by session across the whole test binary.
    static SESSION_ID: std::cell::Cell<&'static str> = const { std::cell::Cell::new("admit") };
}

fn session() -> &'static str {
    SESSION_ID.with(std::cell::Cell::get)
}

/// A handler over a fresh store bound to `session`, with the clock-dependent m0 inputs off. A
/// summarizer run that a pass starts waits for its output to the end of the test, so the stored
/// folds are those that the test wrote.
fn handler_for(session: &'static str) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    handler_with_producer(session, &producer)
}

fn handler_with_producer(
    session: &'static str,
    producer: &Arc<ProducerState>,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    SESSION_ID.with(|id| id.set(session));
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("data")).unwrap();
    std::fs::create_dir_all(dir.path().join("project")).unwrap();
    let data_home = dir.path().join("data");
    let store = MemoryStore::open(&dev_descriptor_at(data_home.to_str().unwrap())).unwrap();
    let (handler, store) = over_store(&dir, store, producer);
    (handler, store, dir)
}

fn user(mid: &str) -> Value {
    json!({
        "mid": mid,
        "ck": {
            "role": "user",
            "content": [{ "kind": { "type": "text", "text": format!("text of {mid}") } }],
            "meta": { "harness_id": mid }
        }
    })
}

/// A transform body: no ordinal anywhere, `boundary` as given.
fn body(mids: &[&str], boundary: Value) -> Value {
    json!({
        "kind": "transform",
        "boundary": boundary,
        "serializer_profile": "owned-llmrunner",
        "session_id": session(),
        "render_config": "cfg0",
        "messages": mids.iter().map(|mid| user(mid)).collect::<Vec<_>>(),
    })
}

fn anchor(mid: &str, sequence: i64) -> Value {
    json!({ "mid": mid, "sequence": sequence })
}

fn segment(sequence: i64, start: i64, end: i64) -> StoredHistorySegment {
    StoredHistorySegment {
        sequence,
        start_message: start,
        end_message: end,
        start_message_id: format!("m{start}#0"),
        end_message_id: format!("m{end}#0"),
        title: format!("S{sequence}"),
        content: format!("summary {sequence}"),
        p1: Some(format!("summary {sequence}")),
        importance: 50,
        ..Default::default()
    }
}

fn mids(range: std::ops::RangeInclusive<u32>) -> Vec<String> {
    range.map(|n| format!("m{n}")).collect()
}

/// The resolution the pass will run under, read before it runs.
fn resolution(store: &MemoryStore, body: &Value) -> crate::window_coverage::Resolved {
    let mut request: TransformRequest = serde_json::from_value(body.clone()).unwrap();
    transform::resolve_window(store, &mut request).unwrap();
    request.coverage.unwrap().resolved.clone()
}

/// Everything a refused or declined pass must leave alone.
fn durable(store: &MemoryStore) -> (Option<u64>, ModuleMeta, Vec<StoredHistorySegment>) {
    let loaded = store.load(session()).unwrap();
    (
        loaded.row_version,
        loaded.meta,
        store.load_history_segments(session()).unwrap(),
    )
}

/// The mids the durable block identities name, sorted.
fn identity_mids(store: &MemoryStore) -> Vec<String> {
    let mut mids: Vec<String> = store
        .all_block_identities_for_test(session())
        .into_keys()
        .collect();
    mids.sort();
    mids
}

/// The recipe operations that keep from the previous output.
fn previous_keeps(response: &Value) -> Vec<Value> {
    response["operations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|op| op["source"] == "previous")
        .cloned()
        .collect()
}

fn served_mids(response: &Value) -> Vec<String> {
    response["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|message| message["meta"]["synthetic"] != true)
        .map(|message| message["meta"]["harness_id"].as_str().unwrap().to_string())
        .collect()
}

async fn raw(handler: &Handler, body: Value) -> PreparedOutcome {
    handler.handle_transform_for_test(test_route(7), body).await
}

fn with_base(mut body: Value) -> Value {
    body["base_revision"] = json!("base-1");
    body
}

/// A session whose first pass folded segments 1 (m1..m2) and 2 (m3..m4) over m1..m6.
async fn folded() -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    folded_as("admit").await
}

/// [`folded`] under its own session, for a test that installs the session-keyed attempt hook.
async fn folded_as(id: &'static str) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir) = handler_for(id);
    store
        .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
        .unwrap();
    let names = mids(1..=6);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let first = call(&handler, body(&names, Value::Null)).await;
    assert_eq!(first["action"], "HARD", "{first}");
    (handler, store, dir)
}

/// A field named `v` or the former `tail_delta` carrier follows the transform method's
/// unknown-field policy: the pass is served exactly as the same body without them.
#[tokio::test(flavor = "current_thread")]
async fn a_body_carrying_v_or_tail_delta_is_served_like_the_body_without_them() {
    let window = body(&["m4", "m5", "m6"], anchor("m4", 2));
    let (handler, store, _dir) = folded().await;
    let plain = call(&handler, window.clone()).await;
    let plain_state = durable(&store);
    for extra in [
        json!({ "v": 2 }),
        json!({ "v": "3" }),
        json!({ "tail_delta": { "after": "fp", "replace_from": 1 } }),
        json!({ "v": 4, "tail_delta": null }),
    ] {
        let (handler, store, _dir) = folded().await;
        let mut carried = window.clone();
        for (key, value) in extra.as_object().unwrap() {
            carried[key] = value.clone();
        }
        let served = call(&handler, carried).await;
        for field in ["status", "action", "committed", "boundary", "messages"] {
            assert_eq!(served[field], plain[field], "{extra} {field}");
        }
        let state = durable(&store);
        assert_eq!(state.0, plain_state.0, "{extra} row_version");
        assert_eq!(state.2, plain_state.2, "{extra} history segments");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn boundary_presence_head_sequence_and_duplicates_are_invalid_params() {
    let (handler, store, _dir) = folded().await;
    let before = durable(&store);
    let mut missing = body(&["m4", "m5"], Value::Null);
    missing.as_object_mut().unwrap().remove("boundary");
    let max_safe = (1i64 << 53) - 1;
    let cases = [
        ("missing boundary", missing),
        ("head is not the mid", body(&["m5", "m6"], anchor("m4", 2))),
        (
            "sequence above 2^53-1",
            body(&["m4"], anchor("m4", max_safe + 1)),
        ),
        (
            "sequence below -(2^53-1)",
            body(&["m4"], anchor("m4", -max_safe - 1)),
        ),
        ("duplicate mid", body(&["m4", "m5", "m5"], anchor("m4", 2))),
    ];
    for (name, case) in cases {
        let (code, _) = error_frame(raw(&handler, with_base(case)).await);
        assert_eq!(code, "invalid_params", "{name}");
    }
    assert_eq!(durable(&store), before);
    store
        .append_history_segments(session(), &[segment(3, 5, 5)])
        .unwrap();
    let before = durable(&store);
    // A pair that the anchor pages do not list is asked for anew, and changes nothing.
    for (name, case) in [
        (
            "the largest safe sequence",
            body(&["m4"], anchor("m4", max_safe)),
        ),
        (
            "a sequence of another message",
            body(&["m5", "m6"], anchor("m5", 2)),
        ),
        ("newer than rendered", body(&["m5", "m6"], anchor("m5", 3))),
    ] {
        let asked = call(&handler, case).await;
        assert_eq!(asked["status"], "boundary_unknown", "{name}: {asked}");
        assert_eq!(asked["committed"], false, "{name}: {asked}");
    }
    assert_eq!(durable(&store), before);
}

/// A `boundary` that fails typed decoding is `bad_request`, whatever else the body carries, and
/// changes nothing.
#[tokio::test(flavor = "current_thread")]
async fn a_boundary_that_does_not_decode_is_bad_request() {
    let (handler, store, _dir) = folded().await;
    let before = durable(&store);
    for boundary in [
        json!({ "sequence": 2 }),
        json!({ "mid": "m4" }),
        json!(5),
        json!({ "mid": "m4", "sequence": 1.5 }),
        json!({ "mid": "m4", "sequence": "2" }),
        json!({ "mid": "m4", "sequence": 9_223_372_036_854_775_808_u64 }),
    ] {
        let (code, _) =
            error_frame(raw(&handler, with_base(body(&["m4"], boundary.clone()))).await);
        assert_eq!(code, "bad_request", "{boundary}");
    }
    let mut carried = body(&["m4"], json!({ "mid": "m4" }));
    carried["v"] = json!(2);
    let (code, _) = error_frame(raw(&handler, with_base(carried)).await);
    assert_eq!(
        code, "bad_request",
        "an ignored field leaves decoding as it was"
    );
    assert_eq!(durable(&store), before);
}

/// A page the envelope splits: every page carries a message, the final page the scalars.
fn pages(whole: &Value) -> Vec<Value> {
    let messages = whole["messages"].as_array().unwrap();
    let total = messages.len();
    messages
        .iter()
        .enumerate()
        .map(|(index, message)| {
            let mut page = if index + 1 == total {
                whole.clone()
            } else {
                json!({ "method": "transform", "session_id": session() })
            };
            page["messages"] = json!([message]);
            page["transform_page_id"] = json!("pages-1");
            page["transform_generation"] = json!(1);
            page["transform_page_index"] = json!(index);
            page["transform_page_total"] = json!(total);
            page["transform_page_complete"] = json!(index + 1 == total);
            page["transform_page_digest"] = json!(transform_page_content_digest(&page));
            page
        })
        .collect()
}

async fn send_pages(handler: &Handler, whole: Value) -> PreparedOutcome {
    let mut outcome = None;
    for page in pages(&with_base(whole)) {
        outcome = Some(raw(handler, page).await);
    }
    outcome.unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn paged_boundary_is_a_final_page_scalar_checked_on_the_assembled_request() {
    let (handler, store, _dir) = folded().await;
    let before = durable(&store);
    let window = body(&["m4", "m5", "m6"], anchor("m4", 2));

    let mut missing = window.clone();
    missing.as_object_mut().unwrap().remove("boundary");
    let (code, _) = error_frame(send_pages(&handler, missing).await);
    assert_eq!(code, "invalid_params");
    let mut off_head = window.clone();
    off_head["boundary"] = anchor("m5", 2);
    let (code, _) = error_frame(send_pages(&handler, off_head).await);
    assert_eq!(code, "invalid_params");

    // A non-message field on a non-final page is refused by the paging rules before any assembly.
    let mut early = pages(&with_base(window.clone()));
    early[0]["boundary"] = Value::Null;
    early[0]["transform_page_digest"] = json!(transform_page_content_digest(&early[0]));
    let (code, _) = error_frame(raw(&handler, early.remove(0)).await);
    assert_eq!(code, "authority_transform_page_protocol_mismatch");
    let (row_version, meta, _) = durable(&store);
    assert_eq!((row_version, meta), (before.0, before.1));

    // A field named `v` on the final page is a scalar the transform ignores.
    let mut carried = window;
    carried["v"] = json!(3);
    let PreparedOutcome::Response(bytes) = send_pages(&handler, carried).await else {
        panic!("the assembled request is served");
    };
    let served: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(served["boundary"], anchor("m4", 2));
}

#[tokio::test(flavor = "current_thread")]
async fn each_resolution_outcome_runs_through_the_handler_with_its_effects() {
    let (handler, store, _dir) = handler_for("admit");
    store
        .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
        .unwrap();

    // FirstPass: no coverage, the whole array numbered from 1.
    let first = body(&["m1", "m2", "m3", "m4", "m5", "m6"], Value::Null);
    let resolved = resolution(&store, &first);
    assert_eq!(resolved.resolution, Resolution::FirstPass);
    assert_eq!(resolved.ordinals, vec![1, 2, 3, 4, 5, 6]);
    let response = call(&handler, first).await;
    assert_eq!(response["action"], "HARD");
    assert_eq!(response["boundary"], anchor("m4", 2));
    assert_eq!(served_mids(&response), ["m5", "m6"]);
    assert!(response.get("coverage_ordinal").is_none());
    assert!(response.get("ordinal_continuation_base").is_none());
    for field in ["messages", "operations"] {
        assert!(
            !response[field].to_string().contains("\"ordinal\""),
            "{field}"
        );
    }
    assert_eq!(
        store.load(session()).unwrap().meta.coverage_ordinal,
        Some(4)
    );

    // Normal: the declared row is the rendered boundary; ordinals continue from its end.
    let normal = body(&["m4", "m5", "m6", "m7"], anchor("m4", 2));
    let resolved = resolution(&store, &normal);
    assert_eq!(resolved.resolution, Resolution::Normal);
    assert_eq!(resolved.ordinals, vec![4, 5, 6, 7]);
    let response = call(&handler, normal).await;
    assert_eq!(response["boundary"], anchor("m4", 2));
    assert_eq!(served_mids(&response), ["m5", "m6", "m7"]);

    // StaleSlice: a fold advanced coverage past the declared row, whose mid is still the head.
    store
        .append_history_segments(session(), &[segment(3, 5, 6)])
        .unwrap();
    store.arm_soft_refresh(session()).unwrap();
    let folded = call(
        &handler,
        body(&["m4", "m5", "m6", "m7", "m8"], anchor("m4", 2)),
    )
    .await;
    assert_eq!(folded["action"], "SOFT");
    assert_eq!(folded["boundary"], anchor("m6", 3));
    let stale = body(&["m4", "m5", "m6", "m7", "m8"], anchor("m4", 2));
    let resolved = resolution(&store, &stale);
    assert_eq!(resolved.resolution, Resolution::StaleSlice { cut: 2 });
    assert_eq!(resolved.anchor.as_ref().unwrap().sequence, 3);
    assert_eq!(resolved.ordinals, vec![6, 7, 8]);
    let sliced = call(&handler, stale).await;
    let observed = ["m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8"];
    assert_eq!(
        identity_mids(&store),
        observed,
        "omitted mids keep their rows"
    );
    let declared = call(&handler, body(&["m6", "m7", "m8"], anchor("m6", 3))).await;
    assert_eq!(served_mids(&sliced), ["m7", "m8"]);
    assert_eq!(sliced["messages"], declared["messages"]);
    assert_eq!(sliced["boundary"], anchor("m6", 3));

    // Revert through a surviving anchor: the pass that sees it removes the later rows and folds.
    let reverted = body(&["m2", "n3"], anchor("m2", 1));
    let resolved = resolution(&store, &reverted);
    assert_eq!(
        resolved.resolution,
        Resolution::Revert {
            keep_through_seq: Some(1)
        }
    );
    assert_eq!(resolved.ordinals, vec![2, 3]);
    let epoch = store.load(session()).unwrap().meta.revert_epoch;
    let hard = call(&handler, reverted.clone()).await;
    assert_eq!(hard["action"], "HARD");
    let with_revert: Vec<&str> = observed.iter().copied().chain(["n3"]).collect();
    assert_eq!(identity_mids(&store), with_revert);
    assert_eq!(hard["reconcile_pending"], false);
    assert_eq!(hard["boundary"], anchor("m2", 1));
    assert_eq!(served_mids(&hard), ["n3"]);
    let loaded = store.load(session()).unwrap();
    assert_eq!(loaded.meta.revert_epoch, epoch + 1);
    assert_eq!(loaded.meta.coverage_ordinal, Some(2));
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
    let steady = call(&handler, reverted).await;
    assert_eq!(steady["action"], "SOFT+");

    // Unknown: the declared sequence names no row; no recipe and nothing written.
    let before = durable(&store);
    let unknown = call(&handler, body(&["m2", "n3"], anchor("m2", 7))).await;
    assert_eq!(unknown["status"], "boundary_unknown");
    assert_eq!(unknown["committed"], false);
    assert_eq!(unknown["action"], "BOUNDARY_UNKNOWN");
    assert!(unknown.get("operations").is_none());
    assert!(unknown.get("boundary").is_none());
    assert_eq!(durable(&store), before);

    // Revert through no anchor: the session is reset and the window served as a first pass.
    let none = body(&["x1"], Value::Null);
    let resolved = resolution(&store, &none);
    assert_eq!(
        resolved.resolution,
        Resolution::Revert {
            keep_through_seq: None
        }
    );
    assert_eq!(resolved.ordinals, vec![1]);
    let reset = call(&handler, none).await;
    assert_eq!(reset["action"], "HARD");
    assert_eq!(reset["boundary"], Value::Null);
    assert_eq!(served_mids(&reset), ["x1"]);
    let loaded = store.load(session()).unwrap();
    assert!(loaded.meta.pending_rewrite.is_none());
    assert_eq!(loaded.meta.revert_epoch, epoch + 2);
    assert!(store.load_history_segments(session()).unwrap().is_empty());
}

/// Acceptance (spec D10, WP-E03 disposition): a revert before the first anchor resets the
/// session in the same pass and serves the window as a first pass numbered from 1; the next
/// fold starts from the surviving array. The pass-through arm is not taken without
/// `lineage_switched`.
#[tokio::test(flavor = "current_thread")]
async fn a_revert_before_the_first_anchor_resets_and_serves_the_window_as_a_first_pass() {
    let (handler, store, _dir) = folded().await;
    let epoch = store.load(session()).unwrap().meta.revert_epoch;
    assert_eq!(
        crate::transform::removed_sequence_range(store.history_segment_ends(session()).unwrap()),
        "1..=2"
    );
    assert_eq!(crate::transform::removed_sequence_range(None), "none");
    let window = body(&["x1", "x2"], Value::Null);
    assert_eq!(
        resolution(&store, &window).resolution,
        Resolution::Revert {
            keep_through_seq: None
        }
    );
    let served = call(&handler, window).await;
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(served["action"], "HARD");
    assert_eq!(served.get("boundary"), Some(&Value::Null));
    assert_eq!(served_mids(&served), ["x1", "x2"]);
    let loaded = store.load(session()).unwrap();
    assert_eq!(loaded.meta.revert_epoch, epoch + 1);
    assert!(loaded.meta.pending_rewrite.is_none());
    assert_eq!(loaded.core.boundary_id, "");
    assert!(store.load_history_segments(session()).unwrap().is_empty());

    // A fold over the surviving array anchors the next pass at its own ordinals.
    store
        .append_history_segments(
            session(),
            &[StoredHistorySegment {
                start_message_id: "x1#0".to_string(),
                end_message_id: "x2#0".to_string(),
                ..segment(1, 1, 2)
            }],
        )
        .unwrap();
    store.arm_soft_refresh(session()).unwrap();
    let next = body(&["x1", "x2", "x3"], Value::Null);
    let resolved = resolution(&store, &next);
    assert_eq!(resolved.resolution, Resolution::FirstPass);
    assert_eq!(resolved.ordinals, vec![1, 2, 3]);
    let folded = call(&handler, next).await;
    assert_eq!(folded["status"], "ok", "{folded}");
    assert_eq!(folded["boundary"], anchor("x2", 1));
    assert_eq!(served_mids(&folded), ["x3"]);
}

/// A write between the reset's resolution and its commit fails the reset's CAS; the pass
/// resolves again, resets once, and serves the first pass.
#[tokio::test(flavor = "current_thread")]
async fn a_cas_conflict_on_the_no_survivor_reset_resolves_again_and_resets_once() {
    let (handler, store, _dir) = folded_as("admit-reset-now-cas").await;
    let epoch = store.load(session()).unwrap().meta.revert_epoch;
    let hook_store = Arc::clone(&store);
    let conflicted = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = Arc::clone(&conflicted);
    install_transform_attempt_hook(session(), move || {
        let loaded = hook_store.load("admit-reset-now-cas").unwrap();
        hook_store
            .commit(
                "admit-reset-now-cas",
                loaded.row_version,
                &loaded.core,
                &loaded.meta,
            )
            .unwrap();
        flag.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    let served = call(&handler, body(&["x1", "x2"], Value::Null)).await;
    assert!(conflicted.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(served["boundary"], Value::Null);
    assert_eq!(served_mids(&served), ["x1", "x2"]);
    assert_eq!(store.load(session()).unwrap().meta.revert_epoch, epoch + 1);
    assert!(store.load_history_segments(session()).unwrap().is_empty());
}

/// A revert under pressure with a pending todo injection, over the folded session plus segment
/// 3, whose end is `end`. Returns the answer of the pass that sees it.
async fn pressured_revert(handler: &Handler, store: &MemoryStore, end: &str) -> Value {
    store
        .append_history_segments(
            session(),
            &[StoredHistorySegment {
                end_message_id: end.to_string(),
                ..segment(3, 5, 6)
            }],
        )
        .unwrap();
    store.arm_soft_refresh(session()).unwrap();
    let loaded = store.load(session()).unwrap();
    let mut meta = loaded.meta.clone();
    meta.last_todo_state =
        Some(r#"[{"content":"t","status":"in_progress","priority":"high"}]"#.to_string());
    store
        .commit(session(), loaded.row_version, &loaded.core, &meta)
        .unwrap();
    let mut reverted = body(&["m2", "n3"], anchor("m2", 1));
    reverted["history_budget_tokens"] = json!(1.0);
    reverted["todo_tool_present"] = json!(true);
    assert_eq!(
        resolution(store, &reverted).resolution,
        Resolution::Revert {
            keep_through_seq: Some(1)
        }
    );
    call(handler, reverted).await
}

/// The revert's HARD keeps every identity row it inherited, whether segment 3 ended at a mid live in
/// the reverted window or at one the revert removed.
#[tokio::test(flavor = "current_thread")]
async fn a_revert_under_pressure_folds_at_once_and_keeps_the_identity_history() {
    for end in ["n3#0", "m6#0"] {
        let (handler, store, _dir) = folded().await;
        let before = identity_mids(&store);
        let folded = pressured_revert(&handler, &store, end).await;
        assert_eq!(folded["status"], "ok", "{end}: {folded}");
        assert_eq!(folded["action"], "HARD", "{end}: {folded}");
        assert_eq!(folded["reconcile_pending"], false, "{end}: {folded}");
        assert_eq!(folded["boundary"], anchor("m2", 1), "{end}: {folded}");
        assert_eq!(served_mids(&folded), ["n3"], "{end}: {folded}");
        let after = identity_mids(&store);
        assert!(
            before
                .iter()
                .chain(&["m2".to_string(), "n3".to_string()])
                .all(|mid| after.contains(mid)),
            "{end}: {after:?}"
        );
    }
}

/// A revert serves every message after the declared anchor, though their ordinals reuse numbers that the
/// removed segment covered: here n3 to n5 take ordinals 3 to 5, and coverage went to 4.
#[tokio::test(flavor = "current_thread")]
async fn a_revert_serves_the_messages_after_the_declared_anchor_and_names_it() {
    let (handler, store, _dir) = folded().await;
    let reverted = body(&["m2", "n3", "n4", "n5"], anchor("m2", 1));
    assert_eq!(
        resolution(&store, &reverted).resolution,
        Resolution::Revert {
            keep_through_seq: Some(1)
        }
    );
    for action in ["HARD", "SOFT+"] {
        let served = call(&handler, reverted.clone()).await;
        assert_eq!(served["action"], action, "{served}");
        assert_eq!(served["reconcile_pending"], false, "{served}");
        assert_eq!(served["boundary"], anchor("m2", 1), "{served}");
        assert_eq!(served_mids(&served), ["n3", "n4", "n5"], "{served}");
    }
}

/// The store that an earlier build can leave. It answered an undo with the summaries as they stood, noted that they are
/// to go, and began a run over the messages behind them. The run's summary ends on a message that the window holds. The
/// next pass removes both, so n3 and n4, which stand under the number of the undone segment, are served again.
#[tokio::test(flavor = "current_thread")]
async fn a_revert_removes_a_summary_that_was_published_behind_the_undone_segments() {
    let (handler, store, dir) = folded().await;
    let seen = body(
        &["m4", "m5", "m6", "n3", "n4", "n5", "n6", "n7"],
        anchor("m4", 2),
    );
    call(&handler, seen).await;
    let loaded = store.load(session()).unwrap();
    let mut core = loaded.core;
    core.reconcile_pending = true;
    store
        .commit(session(), loaded.row_version, &core, &loaded.meta)
        .unwrap();
    store
        .append_history_segments(
            session(),
            &[StoredHistorySegment {
                start_message_id: "n5#0".to_string(),
                end_message_id: "n6#0".to_string(),
                ..segment(3, 5, 6)
            }],
        )
        .unwrap();
    drop(handler);
    drop(store);
    let (handler, store) = reopened(&dir).await;

    let reverted = body(&["m2", "n3", "n4", "n5", "n6", "n7"], anchor("m2", 1));
    let folded = call(&handler, reverted).await;
    assert_eq!(folded["action"], "HARD", "{folded}");
    assert_eq!(folded["reconcile_pending"], false, "{folded}");
    assert_eq!(folded["boundary"], anchor("m2", 1), "{folded}");
    assert_eq!(
        served_mids(&folded),
        ["n3", "n4", "n5", "n6", "n7"],
        "{folded}"
    );
    let kept = store.load_history_segments(session()).unwrap();
    let kept: Vec<i64> = kept.iter().map(|segment| segment.sequence).collect();
    assert_eq!(kept, [1]);
}

/// An archive begins at the first message that has a block, so it leaves out the number of one without any ahead of it. On
/// the branch that the session goes back to, that number can be a message with text. The archive goes all the same, also
/// where a request that says that its session was switched has left it to the next one.
#[tokio::test(flavor = "current_thread")]
async fn a_revert_removes_an_archive_that_leaves_a_number_out() {
    for is_switched in [false, true] {
        let (handler, store, _dir) = handler_for("admit");
        let archive = StoredHistorySegment {
            title: "Archived messages 4-5".to_string(),
            content: String::new(),
            p1: None,
            episode_type: Some(memory_store::ARCHIVE_EPISODE_TYPE.to_string()),
            ..segment(2, 4, 5)
        };
        store
            .replace_history_segments(session(), &[segment(1, 1, 2), archive])
            .unwrap();
        let mut whole = body(&["m1", "m2", "m3", "m4", "m5", "m6"], Value::Null);
        whole["messages"][2]["ck"]["content"] = json!([]);
        let first = call(&handler, whole).await;
        assert_eq!(first["boundary"], anchor("m5", 2), "{first}");

        let mut reverted = body(&["m2", "n3", "n4", "n5", "n6"], anchor("m2", 1));
        if is_switched {
            reverted["lineage_switched"] = json!(true);
            reverted["descent_edge_id"] = json!(1);
            reverted["prior_conversation_key"] = json!("prior");
            reverted["prior_epoch"] = json!(1);
            reverted["new_epoch"] = json!(2);
            reverted["constituents"] = json!([["prior", session(), 2]]);
            let waits = call(&handler, reverted.clone()).await;
            assert_eq!(waits["reconcile_pending"], true, "{waits}");
            reverted["lineage_switched"] = json!(false);
        }
        let folded = call(&handler, reverted).await;
        assert_eq!(folded["reconcile_pending"], false, "{folded}");
        assert_eq!(folded["boundary"], anchor("m2", 1), "{folded}");
        assert_eq!(served_mids(&folded), ["n3", "n4", "n5", "n6"], "{folded}");
        assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
    }
}

/// An archive that begins behind a message without a block no longer stands where that message has text. It goes with the
/// summary behind it, whose last message is gone, and its messages are in the request again.
#[tokio::test(flavor = "current_thread")]
async fn an_archive_that_left_out_the_number_of_a_message_goes_once_that_has_text() {
    let (handler, store, _dir) = handler_for("admit");
    store
        .replace_history_segments(session(), &[segment(1, 1, 2)])
        .unwrap();
    let first = call(&handler, body(&["m1", "m2", "m3"], Value::Null)).await;
    assert_eq!(first["boundary"], anchor("m2", 1), "{first}");
    let archive = StoredHistorySegment {
        title: "Archived messages 4-5".to_string(),
        content: String::new(),
        p1: None,
        episode_type: Some(memory_store::ARCHIVE_EPISODE_TYPE.to_string()),
        ..segment(2, 4, 5)
    };
    store
        .append_history_segments(session(), &[archive, segment(3, 6, 7)])
        .unwrap();

    let mut edited = body(&["m2", "n3", "m4", "m5", "n6", "n7"], anchor("m2", 1));
    edited["render_config"] = json!("cfg1");
    for _ in 0..2 {
        let served = call(&handler, edited.clone()).await;
        assert_eq!(served["boundary"], anchor("m2", 1), "{served}");
        assert_eq!(
            served_mids(&served),
            ["n3", "m4", "m5", "n6", "n7"],
            "{served}"
        );
        assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
    }
}

/// A session that goes on from another one names the message it began at. Where the content of that message is not the
/// one that was kept, each pass defers with the reconcile pending, and none of them begins a run.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_whose_lineage_anchor_fails_its_check_begins_no_run() {
    let (handler, store, _dir) = folded().await;
    let loaded = store.load(session()).unwrap();
    let mut meta = loaded.meta;
    meta.anchor_block_id = Some("m4#0".to_string());
    meta.anchor_content_hash = Some("0".repeat(64));
    meta.ordinal_continuation_base = Some(3);
    meta.descent_completed = true;
    store
        .commit(session(), loaded.row_version, &loaded.core, &meta)
        .unwrap();
    for pass in 1..=2 {
        let answer = call(&handler, body(&["m4", "m5", "m6"], anchor("m4", 2))).await;
        assert_eq!(answer["reconcile_pending"], true, "{pass}: {answer}");
        assert_eq!(
            answer["history_summarizer"]["no_fire"], "reconcile_pending",
            "{pass}: {answer}"
        );
    }
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn an_edit_under_an_unrendered_fold_waits_for_lineage_proof() {
    let (handler, store, _dir) = folded_as("edited-plus-mismatched-lineage").await;
    store
        .append_history_segments(session(), &[segment(3, 5, 6)])
        .unwrap();
    let old = body(&["m4", "m5", "m6"], anchor("m4", 2));
    let source: TransformRequest = serde_json::from_value(old.clone()).unwrap();
    let flattened = crate::wire::project_messages(&source.messages).unwrap();
    let hash: String = flattened
        .blocks
        .iter()
        .find(|block| block.id == "m4#0")
        .unwrap()
        .content_hash
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let mut loaded = store.load(session()).unwrap();
    loaded.meta.anchor_block_id = Some("m4#0".to_string());
    loaded.meta.anchor_content_hash = Some(hash);
    loaded.meta.ordinal_continuation_base = Some(3);
    loaded.meta.descent_completed = true;
    store
        .commit(session(), loaded.row_version, &loaded.core, &loaded.meta)
        .unwrap();
    store.with_fenced_conn_for_test(|conn| {
        conn.execute(
            "INSERT INTO chunk_transcripts
                (session_id, history_segment_seq, start_ordinal, end_ordinal, created_at_ms, transcript_deflate)
             VALUES (?1, 3, 5, 6, 0, X'0102')",
            rusqlite::params![session()],
        )
    }).unwrap();
    let before = durable(&store);
    let old_identity = store.all_block_identities_for_test(session())["m5"].clone();
    let mut corrected = old;
    corrected["messages"][1]["ck"]["content"][0]["kind"]["text"] = json!("the persistent edit");
    let mut mismatched = corrected.clone();
    mismatched["messages"][0]["ck"]["content"][0]["kind"]["text"] = json!("wrong lineage anchor");
    let deferred = call(&handler, mismatched).await;
    assert_eq!(deferred["reconcile_pending"], true, "{deferred}");
    assert_eq!(durable(&store).2, before.2);
    assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch);
    let transcript = store.with_fenced_conn_for_test(|conn| conn.query_row(
        "SELECT transcript_deflate FROM chunk_transcripts WHERE session_id = ?1 AND history_segment_seq = 3",
        rusqlite::params![session()],
        |row| row.get::<_, Vec<u8>>(0),
    )).unwrap();
    assert_eq!(transcript, [1, 2]);
    assert_eq!(
        store.all_block_identities_for_test(session())["m5"],
        old_identity
    );

    let advanced = call(&handler, corrected).await;
    assert_eq!(advanced["status"], "ok", "{advanced}");
    assert_eq!(durable(&store).2, before.2[..2]);
    assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch + 1);
    assert!(served_mids(&advanced).iter().any(|mid| mid == "m5"));
    assert!(
        advanced["messages"]
            .to_string()
            .contains("the persistent edit")
    );
}

/// Arms `id`'s attempt hook to run `step` on each firing with its 1-based count, re-arming
/// while `step` returns true. The hook runs on the pass's thread, where `session()` is not the
/// test's session. Returns the firing count.
fn arm_steps(
    id: &'static str,
    step: impl Fn(u32) -> bool + Send + Sync + 'static,
) -> Arc<std::sync::atomic::AtomicU32> {
    type Step = Arc<dyn Fn(u32) -> bool + Send + Sync>;
    fn arm(id: &'static str, fired: Arc<std::sync::atomic::AtomicU32>, step: Step) {
        install_transform_attempt_hook(id, move || {
            let count = fired.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            if step(count) {
                arm(id, Arc::clone(&fired), Arc::clone(&step));
            }
        });
    }
    let fired = Arc::new(std::sync::atomic::AtomicU32::new(0));
    arm(id, Arc::clone(&fired), Arc::new(step));
    fired
}

/// A commit that moves `id`'s row version under the pass.
fn bump(store: &MemoryStore, id: &str) {
    let loaded = store.load(id).unwrap();
    store
        .commit(id, loaded.row_version, &loaded.core, &loaded.meta)
        .unwrap();
}

/// A reset that loses its CAS on every attempt surfaces the conflict once the retry budget is
/// spent.
#[tokio::test(flavor = "current_thread")]
async fn a_no_survivor_reset_that_always_loses_its_cas_surfaces_the_conflict() {
    let (handler, store, _dir) = folded_as("admit-reset-cas-exhausted").await;
    let hook_store = Arc::clone(&store);
    let fired = arm_steps("admit-reset-cas-exhausted", move |_| {
        bump(&hook_store, "admit-reset-cas-exhausted");
        true
    });
    let served = call(&handler, body(&["x1", "x2"], Value::Null)).await;
    install_transform_attempt_hook(session(), || {});
    assert_eq!(served["status"], "error", "{served}");
    assert_eq!(served["code"], "transform_failed", "{served}");
    assert!(
        served["message"].as_str().unwrap().contains("cas conflict"),
        "{served}"
    );
    assert_eq!(
        fired.load(std::sync::atomic::Ordering::SeqCst),
        crate::transform::MAX_CAS_RETRIES + 1
    );
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 2);
}

/// A committed reset spends no retry: the full budget of transform conflicts after it still
/// ends in a committed first pass.
#[tokio::test(flavor = "current_thread")]
async fn a_committed_reset_leaves_the_whole_retry_budget_to_the_pass() {
    let (handler, store, _dir) = folded_as("admit-reset-then-conflicts").await;
    let hook_store = Arc::clone(&store);
    let retries = crate::transform::MAX_CAS_RETRIES;
    // Firing 1 is the reset; firings 2 through `retries + 1` are the pass's transform commits.
    let fired = arm_steps("admit-reset-then-conflicts", move |count| {
        if count > 1 {
            bump(&hook_store, "admit-reset-then-conflicts");
        }
        count <= retries
    });
    let served = call(&handler, body(&["x1", "x2"], Value::Null)).await;
    assert_eq!(fired.load(std::sync::atomic::Ordering::SeqCst), retries + 1);
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(served["boundary"], Value::Null);
    assert_eq!(served_mids(&served), ["x1", "x2"]);
    assert!(store.load_history_segments(session()).unwrap().is_empty());
}

/// One reset per pass: a writer that restores the pre-reset coverage before the pass commits
/// brings a second no-survivor resolution, which fails the pass instead of resetting again.
#[tokio::test(flavor = "current_thread")]
async fn a_second_no_survivor_resolution_in_one_pass_fails_with_a_cas_conflict() {
    let (handler, store, _dir) = folded_as("admit-reset-twice").await;
    let before = store.load("admit-reset-twice").unwrap();
    let segments = store.load_history_segments("admit-reset-twice").unwrap();
    let hook_store = Arc::clone(&store);
    // Firing 1 is the reset; firing 2, at the transform commit, restores the folded session.
    let fired = arm_steps("admit-reset-twice", move |count| {
        if count == 2 {
            hook_store
                .replace_history_segments("admit-reset-twice", &segments)
                .unwrap();
            let loaded = hook_store.load("admit-reset-twice").unwrap();
            hook_store
                .commit(
                    "admit-reset-twice",
                    loaded.row_version,
                    &before.core,
                    &before.meta,
                )
                .unwrap();
        }
        count < 2
    });
    let window = body(&["x1", "x2"], Value::Null);
    let served = call(&handler, window.clone()).await;
    assert_eq!(fired.load(std::sync::atomic::Ordering::SeqCst), 2);
    assert_eq!(served["status"], "error", "{served}");
    assert_eq!(served["code"], "transform_failed", "{served}");
    assert!(
        served["message"].as_str().unwrap().contains("cas conflict"),
        "{served}"
    );
    assert_eq!(
        resolution(&store, &window).resolution,
        Resolution::Revert {
            keep_through_seq: None
        }
    );
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 2);
}

/// A same-pass reset bumps the revert epoch, so neither the CK nor the native previous output
/// of the reset session is a keep source, though the served window repeats its bytes.
#[tokio::test(flavor = "current_thread")]
async fn a_same_pass_reset_reuses_no_previous_output() {
    let (handler, store, _dir) = folded().await;
    let repeat = call(&handler, body(&["m4", "m5", "m6"], anchor("m4", 2))).await;
    assert!(!previous_keeps(&repeat).is_empty(), "{repeat}");
    let window = body(&["m5", "m6"], Value::Null);
    assert_eq!(
        resolution(&store, &window).resolution,
        Resolution::Revert {
            keep_through_seq: None
        }
    );
    let reset = call(&handler, window).await;
    assert_eq!(served_mids(&reset), ["m5", "m6"]);
    assert_eq!(previous_keeps(&reset), Vec::<Value>::new(), "{reset}");

    let (handler, store, _dir) = handler_for("admit-native-reset");
    store
        .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
        .unwrap();
    let names = mids(1..=6);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    call(&handler, native_body(&names, Value::Null)).await;
    let repeat = call(&handler, native_body(&["m4", "m5", "m6"], anchor("m4", 2))).await;
    assert!(!previous_keeps(&repeat).is_empty(), "{repeat}");
    let window = native_body(&["m5", "m6"], Value::Null);
    assert_eq!(
        resolution(&store, &window).resolution,
        Resolution::Revert {
            keep_through_seq: None
        }
    );
    let reset = call(&handler, window).await;
    assert_eq!(reset["status"], "ok", "{reset}");
    assert_eq!(previous_keeps(&reset), Vec::<Value>::new(), "{reset}");
}

/// A revert through no anchor that the pending-rewrite arm does not take: a lineage-switched
/// window over a session that carries a lineage anchor and continuation base, as lineage
/// descent writes them. The switched pass defers; a new pass without the switch removes
/// every segment, and `interrupt` runs between that removal's commit and the
/// pass's terminal commit. Returns the window and the interrupted pass's own answer.
async fn unanchored_revert(
    id: &'static str,
    interrupt: impl Fn(&MemoryStore, &str) + Send + Sync + 'static,
) -> (
    Handler,
    Arc<MemoryStore>,
    tempfile::TempDir,
    u64,
    Value,
    Value,
) {
    let (handler, store, dir) = handler_for(id);
    store
        .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
        .unwrap();
    let names = mids(1..=6);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    assert_eq!(
        call(&handler, body(&names, Value::Null)).await["action"],
        "HARD"
    );
    let loaded = store.load(session()).unwrap();
    let mut meta = loaded.meta.clone();
    meta.anchor_block_id = Some("m1#0".to_string());
    // The window never carries `m1`, so the hash is never compared.
    meta.anchor_content_hash = Some("0".repeat(64));
    meta.ordinal_continuation_base = Some(6);
    meta.descent_completed = true;
    store
        .commit(session(), loaded.row_version, &loaded.core, &meta)
        .unwrap();
    let mut window = body(&["x1", "x2"], Value::Null);
    for (field, value) in [
        ("lineage_switched", json!(true)),
        ("descent_edge_id", json!(1)),
        ("prior_conversation_key", json!("prior")),
        ("prior_epoch", json!(1)),
        ("new_epoch", json!(2)),
        ("constituents", json!([["prior", id, 2]])),
    ] {
        window[field] = value;
    }
    assert_eq!(
        resolution(&store, &window).resolution,
        Resolution::Revert {
            keep_through_seq: None
        }
    );
    let soft = call(&handler, window.clone()).await;
    assert_eq!(soft["reconcile_pending"], true, "{soft}");
    window["lineage_switched"] = json!(false);
    let hook_store = Arc::clone(&store);
    arm_steps(id, move |step| {
        if step == 1 {
            // The no-survivor reset now runs in its own eligible pass before the fold.
            return true;
        }
        assert!(
            hook_store.load_history_segments(id).unwrap().is_empty(),
            "the interruption lands after the removal commit"
        );
        interrupt(&hook_store, id);
        false
    });
    let answer = call(&handler, window.clone()).await;
    (handler, store, dir, meta.revert_epoch, window, answer)
}

/// Removing every segment is the reset of spec D10: the continuation base goes with the
/// history, so the next `null` pass is a first pass numbered from 1, not a lineage refusal.
async fn assert_reset_converges(handler: &Handler, store: &MemoryStore, epoch: u64, window: Value) {
    assert!(store.load_history_segments(session()).unwrap().is_empty());
    let loaded = store.load(session()).unwrap();
    assert_eq!(loaded.meta.revert_epoch, epoch + 1);
    assert_eq!(loaded.meta.ordinal_continuation_base, None);
    assert_eq!(loaded.meta.anchor_block_id, None);
    assert_eq!(loaded.meta.anchor_content_hash, None);
    assert!(!loaded.meta.descent_completed);
    let resolved = resolution(store, &window);
    assert_eq!(resolved.resolution, Resolution::FirstPass);
    assert_eq!(resolved.ordinals, vec![1, 2]);
    let next = call(handler, window).await;
    assert_eq!(next["status"], "ok", "{next}");
    assert_eq!(next["boundary"], Value::Null);
    assert_eq!(served_mids(&next), ["x1", "x2"]);
}

#[tokio::test(flavor = "current_thread")]
async fn a_revert_through_no_anchor_outside_the_pending_rewrite_arm_removes_every_segment() {
    let (handler, store, _dir, epoch, window, hard) =
        unanchored_revert("admit-reset", |_, _| {}).await;
    assert_eq!(hard["action"], "HARD", "{hard}");
    assert_eq!(hard["reconcile_pending"], false);
    assert_eq!(hard["boundary"], Value::Null);
    // `Revert { None }` stamps the window without the continuation base the reset clears, so
    // what the pass served and hands the summarizer is numbered as the next first pass numbers it.
    let TransformSnapshotLookup::Ready(lease) =
        handler.transform_snapshots.lock().unwrap().get(session())
    else {
        panic!("the reset pass publishes a ready snapshot");
    };
    let ordinals: Vec<u64> = lease.request.messages.iter().map(|m| m.ordinal).collect();
    assert_eq!(ordinals, [1, 2]);
    drop(lease);
    assert_reset_converges(&handler, &store, epoch, window).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_cas_conflict_after_the_unanchored_revert_removal_converges() {
    let (handler, store, _dir, epoch, window, answer) =
        unanchored_revert("admit-reset-cas", |store, session| {
            let loaded = store.load(session).unwrap();
            store
                .commit(session, loaded.row_version, &loaded.core, &loaded.meta)
                .unwrap();
        })
        .await;
    assert_eq!(answer["status"], "ok", "{answer}");
    assert_eq!(answer["boundary"], Value::Null);
    assert_reset_converges(&handler, &store, epoch, window).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_panic_plus_reopen_after_the_unanchored_revert_removal_converges() {
    let (handler, store, dir, epoch, window, answer) =
        unanchored_revert("admit-reset-kill", |_, _| {
            panic!("the pass dies after the removal commit")
        })
        .await;
    assert_eq!(answer["code"], "internal_error", "{answer}");
    drop(handler);
    drop(store);
    let (handler, store) = reopened(&dir).await;
    assert_reset_converges(&handler, &store, epoch, window).await;
}

/// A publish during a null-boundary pass cannot move its cut: only rows the rendered boundary
/// covers are stale-slice candidates. The request has not declared that boundary, so its pass is
/// held: the newer row is neither cut at nor folded, and m3 is served. The request that declares
/// the rendered boundary folds it. The ready snapshot holds the resolved window the pass served
/// (its input).
#[tokio::test(flavor = "current_thread")]
async fn a_publish_during_a_null_boundary_pass_keeps_the_cut_at_the_rendered_boundary() {
    let (handler, store, _dir) = handler_for("admit-cut");
    store
        .replace_history_segments(session(), &[segment(1, 1, 2)])
        .unwrap();
    let host = mids(1..=7);
    let host: Vec<&str> = host.iter().map(String::as_str).collect();
    let first = call(&handler, body(&host[..6], Value::Null)).await;
    assert_eq!(first["boundary"], anchor("m2", 1));
    let window = body(&host, Value::Null);
    assert_eq!(
        resolution(&store, &window).resolution,
        Resolution::StaleSlice { cut: 1 }
    );
    let hook_store = Arc::clone(&store);
    let published = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = Arc::clone(&published);
    install_transform_attempt_hook(session(), move || {
        hook_store
            .append_history_segments("admit-cut", &[segment(2, 3, 4)])
            .unwrap();
        hook_store.arm_soft_refresh("admit-cut").unwrap();
        flag.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    let served = call(&handler, window).await;
    assert_eq!(served["status"], "ok", "{served}");
    assert!(published.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(served_mids(&served), ["m3", "m4", "m5", "m6", "m7"]);
    assert_eq!(served["boundary"], anchor("m2", 1));
    let core = store.load("admit-cut").unwrap().core;
    assert!(core.boundary_id.starts_with("m2#"), "{}", core.boundary_id);
    assert_eq!(
        ready_snapshot_mids(&handler),
        ["m2", "m3", "m4", "m5", "m6", "m7"]
    );
    // Segment 2 (m3..m4) is rendered for the request that declares segment 1, once a refresh is owed again.
    store.arm_soft_refresh("admit-cut").unwrap();
    let declared = call(&handler, body(&host[1..], anchor("m2", 1))).await;
    assert_eq!(served_mids(&declared), ["m5", "m6", "m7"]);
    assert_eq!(declared["boundary"], anchor("m4", 2));
}

/// A recomp reset after the handler's resolution moves the cut (the retry resolves a first
/// pass); the retry serves the new cut, and the ready snapshot holds that window, not the first.
#[tokio::test(flavor = "current_thread")]
async fn a_reset_that_moves_the_cut_leaves_the_served_window_in_the_ready_snapshot() {
    let (handler, store, _dir) = handler_for("admit-reset-cut");
    store
        .replace_history_segments(session(), &[segment(1, 1, 2)])
        .unwrap();
    let host = mids(1..=7);
    let host: Vec<&str> = host.iter().map(String::as_str).collect();
    let first = call(&handler, body(&host[..6], Value::Null)).await;
    assert_eq!(first["boundary"], anchor("m2", 1));
    let hook_store = Arc::clone(&store);
    install_transform_attempt_hook(session(), move || {
        let loaded = hook_store.load("admit-reset-cut").unwrap();
        hook_store
            .reset_session_for_recomp("admit-reset-cut", loaded.row_version)
            .unwrap();
    });
    let served = call(&handler, body(&host, Value::Null)).await;
    assert_eq!(served["status"], "ok", "{served}");
    let whole = ["m1", "m2", "m3", "m4", "m5", "m6", "m7"];
    assert_eq!(served_mids(&served), whole);
    assert_eq!(served["boundary"], Value::Null);
    assert_eq!(ready_snapshot_mids(&handler), whole);
}

fn ready_snapshot_mids(handler: &Handler) -> Vec<String> {
    let TransformSnapshotLookup::Ready(lease) =
        handler.transform_snapshots.lock().unwrap().get(session())
    else {
        panic!("the accepted pass publishes a ready snapshot");
    };
    lease
        .request
        .messages
        .iter()
        .map(|message| message.mid.clone())
        .collect()
}

fn native_user(mid: &str) -> Value {
    json!({
        "info": { "id": mid, "role": "user" },
        "parts": [{ "type": "text", "text": format!("text of {mid}") }],
    })
}

/// The native form of `body`: the CK messages decoded from the native window.
fn native_body(mids: &[&str], boundary: Value) -> Value {
    let native: Vec<Value> = mids.iter().map(|mid| native_user(mid)).collect();
    let decoded = crate::codec::decode_opencode(&native);
    let messages: Vec<Value> = decoded
        .messages
        .iter()
        .map(|message| json!({ "mid": message.mid, "ck": message.ck }))
        .collect();
    let mut body = native_rows(&native, boundary);
    body["messages"] = json!(messages);
    body
}

/// WP-P05 at the handler: after a stale cut the recipe's input keeps address the submitted
/// window, and the test client's application against that window reconstructs the output.
#[tokio::test(flavor = "current_thread")]
async fn stale_slice_input_keeps_address_the_submitted_native_window() {
    let (handler, store, _dir) = handler_for("admit");
    store
        .replace_history_segments(session(), &[segment(1, 1, 2)])
        .unwrap();
    let first = call(&handler, native_body(&["m1", "m2", "m3"], Value::Null)).await;
    assert_eq!(first["boundary"], anchor("m2", 1));
    store
        .append_history_segments(session(), &[segment(2, 3, 4)])
        .unwrap();
    store.arm_soft_refresh(session()).unwrap();
    let window = ["m2", "m3", "m4", "m5", "m6"];
    let folded = call(&handler, native_body(&window, anchor("m2", 1))).await;
    assert_eq!(folded["boundary"], anchor("m4", 2));
    let stale = native_body(&window, anchor("m2", 1));
    assert_eq!(
        resolution(&store, &stale).resolution,
        Resolution::StaleSlice { cut: 2 }
    );
    // No previous output is offered, so unchanged messages can only be kept from the input.
    let mut stale = stale;
    stale["previous_output_revision"] = Value::Null;
    let response = call(&handler, stale).await;
    let keeps: Vec<u64> = response["operations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|op| op["op"] == "keep" && op["source"] == "input")
        .map(|op| op["start"].as_u64().unwrap())
        .collect();
    assert!(!keeps.is_empty(), "{response}");
    assert!(keeps.iter().all(|start| *start >= 2), "{keeps:?}");
    let served: Vec<&str> = response["native_messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|message| message["info"]["id"].as_str())
        .filter(|id| id.starts_with('m'))
        .collect();
    assert_eq!(served, ["m5", "m6"]);
}

/// A handler over the store at `dir`, once what a dropped one still had under way has let go of it. A run waits as in
/// [`handler_for`].
async fn reopened(dir: &tempfile::TempDir) -> (Handler, Arc<MemoryStore>) {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let data_home = dir.path().join("data");
    let store = reopen_store_after_restart(data_home.to_str().unwrap()).await;
    over_store(dir, store, &producer)
}

/// A handler over `store`, bound as `golden_handler` binds it.
fn over_store(
    dir: &tempfile::TempDir,
    store: MemoryStore,
    producer: &Arc<ProducerState>,
) -> (Handler, Arc<MemoryStore>) {
    let store = Arc::new(store);
    let handler = Handler::with_producer_factory_config_resolver(
        Arc::new(TestProducerFactory {
            state: Arc::clone(producer),
        }),
        default_test_config(),
        Arc::new(MissingSessionResolver),
    );
    handler.install_store_for_test(Arc::clone(&store));
    let mut binding = binding(dir.path().join("project").to_str().unwrap(), session());
    binding.config.temporal_awareness = false;
    binding.config.inject_docs = false;
    handler.bind_route(test_route(7), binding);
    (handler, store)
}

/// One discovery walk and transform as the plugin runs them for `host`: the newest listed
/// anchor in use that the host holds, else `null` with the whole host.
async fn plugin_pass(handler: &Handler, host: &[&str]) -> Value {
    let (at, boundary) = discovered(handler, host).await;
    call(handler, body(&host[at..], boundary)).await
}

async fn discovered(handler: &Handler, host: &[&str]) -> (usize, Value) {
    let mut before = None::<i64>;
    loop {
        let mut request = json!({ "method": "transform.boundary", "session_id": session() });
        if let Some(before) = before {
            request["before_sequence"] = json!(before);
        }
        let PreparedOutcome::Response(bytes) = handler.dispatch_value(test_route(7), request).await
        else {
            panic!("discovery answers a page");
        };
        let page: Value = serde_json::from_slice(&bytes).unwrap();
        let anchors = page["anchors"].as_array().unwrap();
        let Some(last) = anchors.last() else {
            return (0, Value::Null);
        };
        let in_use = anchors.iter().filter(|anchor| anchor["in_use"] != false);
        if let Some(found) = in_use.into_iter().find_map(|found| {
            let at = host.iter().position(|mid| found["mid"] == *mid)?;
            Some((at, found.clone()))
        }) {
            return found;
        }
        before = last["sequence"].as_i64();
    }
}

/// The interrupted-revert history of spec D10. The pass that sees the revert truncates to the surviving
/// anchor, and `interrupt` runs between that commit and the pass's terminal commit. Returns the
/// interrupted pass's own answer.
async fn interrupted_revert(
    id: &'static str,
    interrupt: impl Fn(&MemoryStore, &str) + Send + Sync + 'static,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, u64, Value) {
    let (handler, store, dir) = handler_for(id);
    store
        .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
        .unwrap();
    let names = mids(1..=6);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    assert_eq!(
        plugin_pass(&handler, &names).await["boundary"],
        anchor("m4", 2)
    );
    // The plugin applied that answer and declares its boundary, so a walk lists it as in use from here on.
    let declared = call(&handler, body(&names[3..], anchor("m4", 2))).await;
    assert_eq!(declared["boundary"], anchor("m4", 2), "{declared}");
    let epoch = store.load(session()).unwrap().meta.revert_epoch;
    // The host reverts past m4 and appends n3. The hook fires ahead of the truncate as well.
    let hook_store = Arc::clone(&store);
    arm_steps(id, move |_| {
        if hook_store.load_history_segments(id).unwrap().len() == 2 {
            return true;
        }
        interrupt(&hook_store, id);
        false
    });
    let answer = call(&handler, retained_pass()).await;
    (handler, store, dir, epoch, answer)
}

/// The host after the revert, and the pass the plugin sends with its retained anchor (m2, 1).
const REVERTED: [&str; 3] = ["m1", "m2", "n3"];

fn retained_pass() -> Value {
    body(&REVERTED[1..], anchor("m2", 1))
}

/// The fold D10 names: a HARD against the surviving anchor, the epoch moved once, one segment.
fn assert_folded(store: &MemoryStore, answer: &Value, epoch: u64) {
    assert_eq!(answer["action"], "HARD", "{answer}");
    assert_eq!(answer["reconcile_pending"], false);
    assert_eq!(answer["boundary"], anchor("m2", 1));
    assert_eq!(served_mids(answer), ["n3"]);
    assert_eq!(store.load(session()).unwrap().meta.revert_epoch, epoch + 1);
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
}

/// After the fold: its compose minted the surviving anchor live, so it skipped the truncate
/// branch (D10's no-op path); a truncate re-entered at the same keep point changes neither
/// epoch nor row version, and the next pass is steady.
async fn assert_steady(handler: &Handler, store: &MemoryStore, epoch: u64) {
    let loaded = store.load(session()).unwrap();
    let again = store
        .truncate_history_segments_for_revert(session(), 1, loaded.row_version)
        .unwrap();
    assert_eq!(again.revert_epoch, epoch + 1);
    assert_eq!(Some(again.row_version), loaded.row_version);
    let steady = plugin_pass(handler, &REVERTED).await;
    assert_eq!(steady["action"], "SOFT+");
    assert_eq!(store.load(session()).unwrap().meta.revert_epoch, epoch + 1);
}

/// The conflict makes the same request resolve again: the surviving anchor is now rendered, so
/// the retry folds against it and the request answers the HARD, never `boundary_unknown`.
#[tokio::test(flavor = "current_thread")]
async fn a_cas_conflict_after_the_revert_truncate_folds_in_the_same_request() {
    let (handler, store, _dir, epoch, answer) =
        interrupted_revert("admit-cas", |store, session| {
            let loaded = store.load(session).unwrap();
            store
                .commit(session, loaded.row_version, &loaded.core, &loaded.meta)
                .unwrap();
        })
        .await;
    assert_folded(&store, &answer, epoch);
    assert_steady(&handler, &store, epoch).await;
}

/// A panic after the truncate commit, then a reopened store: discovery lists the surviving
/// anchor, and the plugin's retained anchor folds against it on the next pass with no
/// `boundary_unknown` and no `null` whole-array pass.
#[tokio::test(flavor = "current_thread")]
async fn a_panic_plus_reopen_after_the_revert_truncate_folds_on_the_next_pass() {
    let (handler, store, dir, epoch, answer) = interrupted_revert("admit-kill", |_, _| {
        panic!("the pass dies after the truncate commit")
    })
    .await;
    assert_eq!(answer["code"], "internal_error", "{answer}");
    drop(handler);
    drop(store);
    let (handler, store) = reopened(&dir).await;
    let truncated = store.load(session()).unwrap();
    assert_eq!(truncated.meta.revert_epoch, epoch + 1);
    assert!(truncated.core.reconcile_pending);
    let PreparedOutcome::Response(bytes) = handler
        .dispatch_value(
            test_route(7),
            json!({ "method": "transform.boundary", "session_id": session() }),
        )
        .await
    else {
        panic!("discovery answers a page");
    };
    let page: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(page["anchors"], json!([anchor("m2", 1)]));
    let answer = call(&handler, retained_pass()).await;
    assert_folded(&store, &answer, epoch);
    assert_steady(&handler, &store, epoch).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_revert_on_a_render_config_change_folds_from_the_surviving_anchor() {
    let (handler, store, _dir) = folded().await;
    let mut reverted = body(&["m2", "n3"], anchor("m2", 1));
    reverted["render_config"] = json!("cfg1");
    let hard = call(&handler, reverted).await;
    assert_eq!(hard["action"], "HARD", "{hard}");
    assert_eq!(hard["reconcile_pending"], false);
    assert_eq!(hard["boundary"], anchor("m2", 1));
    assert_eq!(served_mids(&hard), ["n3"]);
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
}

/// Memory can be switched off between a fold and an undo. The pass that sees the undo folds at once, so
/// what the older fold froze of memory goes out no more.
#[tokio::test(flavor = "current_thread")]
async fn an_undo_behind_a_memory_switch_sends_no_memory_once_more() {
    const PROFILE: &str = "Prefers short commit subjects.";
    const RULE: &str = "Keep the public contract.";
    for (id, off) in [
        ("undo-memory-off", "memory.enabled"),
        ("undo-inject-off", "memory.auto_inject.enabled"),
    ] {
        let (handler, store, dir) = handler_for(id);
        store
            .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
            .unwrap();
        handler.kernel.set_expected(true);
        let (root, policy) = (dir.path().join("kernel"), StoreOpenPolicy::default());
        let cancel = handler.cancel.clone();
        handler.kernel.open(root, policy, cancel).await;
        let kernel = handler.kernel.kernel_store().unwrap();
        let project =
            binding(dir.path().join("project").to_str().unwrap(), session()).kernel_project;
        let rule = [("object-rule", None, RULE)];
        crate::kernel_routes::project::tests::lay(&kernel, &project, &rule);
        let window = ["m1", "m2", "m3", "m4", "m5", "m6"];
        let first = call(&handler, native_body(&window, Value::Null)).await;
        assert!(first.to_string().contains("summary 2"), "{off}: {first}");
        assert!(first.to_string().contains(RULE), "{off}: {first}");
        crate::transform::tests::lay_profile_in_stored_m0(&store, session(), PROFILE);
        let steady = call(&handler, native_body(&window[3..], anchor("m4", 2))).await;
        assert!(steady.to_string().contains(PROFILE), "{off}: {steady}");

        let mut bound = binding(dir.path().join("project").to_str().unwrap(), session());
        bound.config.temporal_awareness = false;
        bound.config.inject_docs = false;
        if off == "memory.enabled" {
            bound.config.memory_enabled = false;
        } else {
            bound.config.memory_auto_inject = false;
        }
        handler.bind_route(test_route(7), bound);
        let undo = native_body(&["m2", "m3", "m9"], anchor("m2", 1));
        let undone = call(&handler, undo).await;
        assert_eq!(undone["action"], "HARD", "{off}: {undone}");
        assert_eq!(native_served(&undone), ["m3", "m9"], "{off}");
        let served = undone.to_string();
        assert!(served.contains("summary 1"), "{off}: {served}");
        assert!(!served.contains("summary 2"), "{off}: {served}");
        assert!(!served.contains(PROFILE), "{off}: {served}");
        assert!(!served.contains(RULE), "{off}: {served}");
        assert_eq!(durable(&store).2.len(), 1, "{off}");

        let next = native_body(&["m2", "m3", "m9", "m10"], anchor("m2", 1));
        let next = call(&handler, next).await;
        assert_ne!(next["action"], "HARD", "{off}: {next}");
        assert_eq!(native_served(&next), ["m3", "m9", "m10"], "{off}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_window_at_the_cap_keeps_its_cache_once_a_soft_has_rendered_the_newest_segment() {
    let (handler, store, _dir) = folded_as("cap-after-soft").await;
    store
        .append_history_segments(session(), &[segment(3, 5, 6)])
        .unwrap();
    store.arm_soft_refresh(session()).unwrap();
    let soft = call(
        &handler,
        body(&["m4", "m5", "m6", "m7", "m8"], anchor("m4", 2)),
    )
    .await;
    assert_eq!(soft["action"], "SOFT");
    assert_eq!(soft["boundary"], anchor("m6", 3));
    let loaded = store.load(session()).unwrap();
    assert_eq!(loaded.meta.folded_history_segment_seq, 2);

    let cap = crate::history_summarizer_archive::WINDOW_CAP_BLOCKS as u32;
    let window = mids(6..=6 + cap);
    let window: Vec<&str> = window.iter().map(String::as_str).collect();
    let capped = call(&handler, body(&window, anchor("m6", 3))).await;
    assert!(capped["timings"]["ledger"]["window_blocks"].as_u64() >= Some(u64::from(cap)));
    assert_ne!(capped["action"], "HARD", "{capped}");
    assert_eq!(capped["boundary"], anchor("m6", 3));
}

/// Stores a to-do pair that was frozen behind the message `anchor_mid`, with what `change` sets beside it.
fn freeze_todo_pair_behind(
    store: &MemoryStore,
    anchor_mid: &str,
    change: impl FnOnce(&mut ModuleMeta),
) {
    let todos = r#"[{"content":"t","status":"in_progress","priority":"high"}]"#;
    let pair = crate::injection::build_synthetic_todo_pair(todos)
        .unwrap()
        .freeze_at(Some(anchor_mid.to_string()));
    let loaded = store.load(session()).unwrap();
    let mut meta = loaded.meta.clone();
    meta.synthetic_todo = Some(pair);
    meta.last_todo_state = Some(todos.to_string());
    change(&mut meta);
    store
        .commit(session(), loaded.row_version, &loaded.core, &meta)
        .unwrap();
}

/// A window that a suffix follows says nothing of what stands behind it: which message is the
/// newest, or whether one that is absent is gone. The same window as the whole array says both.
#[tokio::test(flavor = "current_thread")]
async fn a_window_that_a_suffix_follows_is_not_taken_for_the_whole_array() {
    for suffix_follows in [true, false] {
        let (handler, store, _dir) = folded_as("suffix-follows").await;
        freeze_todo_pair_behind(&store, "m9", |meta| {
            meta.newest_live_block_id = Some("m12#0".to_string());
        });

        let mut window = body(&["m4", "m5", "m6"], anchor("m4", 2));
        window["suffix_follows"] = json!(suffix_follows);
        let served = call(&handler, window).await;
        assert_eq!(served["status"], "ok", "{served}");
        assert_eq!(served_mids(&served), ["m5", "m6"]);

        let meta = store.load(session()).unwrap().meta;
        assert_eq!(
            meta.synthetic_todo.is_some(),
            suffix_follows,
            "the pair whose anchor is not in the window"
        );
        assert_eq!(
            meta.newest_live_block_id.as_deref(),
            Some(if suffix_follows { "m12#0" } else { "m6#0" }),
        );
        let ready = matches!(
            handler.transform_snapshots.lock().unwrap().get(session()),
            TransformSnapshotLookup::Ready(_)
        );
        assert_eq!(ready, !suffix_follows, "a wrapup counts from the newest");
    }
}

/// The consumer ends its window at the cap by its own count, so the daemon folds what is published
/// behind such a window whatever its own count and the pressure say.
#[tokio::test(flavor = "current_thread")]
async fn a_window_that_a_suffix_follows_folds_what_is_published_without_pressure() {
    for suffix_follows in [true, false] {
        let (handler, store, _dir) = folded_as("suffix-folds").await;
        store
            .append_history_segments(session(), &[segment(3, 5, 6)])
            .unwrap();
        // The fold covers the message that the frozen to-do pair stands behind.
        freeze_todo_pair_behind(&store, "m6", |_| {});
        let mut window = body(&["m4", "m5", "m6", "m7", "m8"], anchor("m4", 2));
        window["suffix_follows"] = json!(suffix_follows);
        window["todo_tool_present"] = json!(true);
        let served = call(&handler, window).await;
        assert_eq!(served["status"], "ok", "{served}");
        assert_eq!(served["action"] == "HARD", suffix_follows, "{served}");
        let (boundary, next) = if suffix_follows {
            (anchor("m6", 3), &["m6", "m7", "m8"][..])
        } else {
            (anchor("m4", 2), &["m4", "m5", "m6", "m7", "m8"][..])
        };
        assert_eq!(served["boundary"], boundary);
        let pair = store.load(session()).unwrap().meta.synthetic_todo;
        assert_eq!(pair.is_some(), !suffix_follows, "a covered place is none");
        // The next window reaches the newest message, and its pass meets no pair without a place.
        let mut whole = body(next, boundary);
        whole["todo_tool_present"] = json!(true);
        let whole = call(&handler, whole).await;
        assert_eq!(whole["status"], "ok", "{whole}");
    }
}

/// Where the last number of a fold lies behind a window that a suffix follows, its end can stand there. The
/// pass then changes nothing and asks for the whole array, which shows whether the message is gone.
#[tokio::test(flavor = "current_thread")]
async fn a_window_that_a_suffix_follows_takes_no_fold_for_undone() {
    let published = segment(3, 5, 6);
    for (window, boundary, published) in [
        // No anchor of the session is here, as where one was rendered behind the discovery.
        (&["m1"][..], Value::Null, None),
        // The declared fold is older than the rendered one, whose end is not here.
        (&["m2", "m3"][..], anchor("m2", 1), None),
        // The newest fold is published and not rendered, and its end is not here.
        (&["m4", "m5"][..], anchor("m4", 2), Some(&published)),
    ] {
        for reconcile_pending in [false, true] {
            let (handler, store, _dir) = folded_as("suffix-absence").await;
            if let Some(published) = published {
                store
                    .append_history_segments(session(), std::slice::from_ref(published))
                    .unwrap();
            }
            let mut loaded = store.load(session()).unwrap();
            loaded.core.reconcile_pending = reconcile_pending;
            store
                .commit(session(), loaded.row_version, &loaded.core, &loaded.meta)
                .unwrap();
            let before = durable(&store);
            let mut request = body(window, boundary.clone());
            request["suffix_follows"] = json!(true);
            let asked = call(&handler, request.clone()).await;
            assert_eq!(asked["status"], "boundary_unknown", "{window:?} {asked}");
            assert_eq!(durable(&store), before, "{window:?}");

            // The same messages as the whole array: what is not here is gone.
            request["suffix_follows"] = json!(false);
            let whole = call(&handler, request).await;
            assert_eq!(whole["status"], "ok", "{window:?} {whole}");
        }
    }
}

/// A run can publish the next fold while a pass is under way, and it can end on a message behind the
/// window. That is no fault of the run: the pass asks for the whole array, and the session's state and
/// summaries stay as they were. The cases are the three places that compose a fold: a full render, a
/// delta, and a delta that grew past its budget. Without a suffix the first is a delta as well.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_published_during_the_pass_of_a_window_that_a_suffix_follows_asks_for_the_whole() {
    for (name, published, budget) in [
        ("a full render", true, None),
        ("a delta", false, None),
        ("a delta past its budget", false, Some(1.0)),
    ] {
        for suffix_follows in [true, false] {
            let case = format!("{name}, {suffix_follows}");
            let (handler, store, _dir) = folded_as("suffix-published-late").await;
            if published {
                store
                    .append_history_segments(session(), &[segment(3, 5, 6)])
                    .unwrap();
            }
            store.arm_soft_refresh(session()).unwrap();
            let before = durable(&store);
            let late = if published {
                segment(4, 7, 10)
            } else {
                segment(3, 5, 10)
            };
            let (hook_store, hook_fold) = (Arc::clone(&store), late.clone());
            install_transform_attempt_hook("fold_compose:suffix-published-late", move || {
                hook_store
                    .append_history_segments(
                        "suffix-published-late",
                        std::slice::from_ref(&hook_fold),
                    )
                    .unwrap();
            });
            let mut window = body(&["m4", "m5", "m6", "m7", "m8"], anchor("m4", 2));
            window["suffix_follows"] = json!(suffix_follows);
            if let Some(budget) = budget {
                window["history_budget_tokens"] = json!(budget);
            }
            let answer = call(&handler, window).await;
            let status = if suffix_follows {
                "boundary_unknown"
            } else {
                "error"
            };
            assert_eq!(answer["status"], status, "{case}: {answer}");
            let after = durable(&store);
            assert_eq!((after.0, &after.1), (before.0, &before.1), "{case}");
            let (newest, older) = after.2.split_last().unwrap();
            assert_eq!(newest.end_message_id, late.end_message_id, "{case}");
            assert_eq!(older, before.2, "{case}");

            let whole = mids(4..=12);
            let whole: Vec<&str> = whole.iter().map(String::as_str).collect();
            let served = call(&handler, body(&whole, anchor("m4", 2))).await;
            assert_eq!(served["status"], "ok", "{case}: {served}");
            assert_eq!(
                served["boundary"],
                anchor("m10", late.sequence),
                "{case}: {served}"
            );
            assert_eq!(served_mids(&served), ["m11", "m12"], "{case}");
        }
    }
}

/// A run can publish what it has read while the pass behind an undo of that is under way. The fold ends
/// on a message that is gone, so the pass begins anew, removes it and serves what the user has now.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_published_during_the_pass_behind_an_undo_of_its_end_is_removed() {
    for budget in [None, Some(1.0)] {
        let (handler, store, _dir) = folded_as("undone-published-late").await;
        store.arm_soft_refresh(session()).unwrap();
        let before = store.load_history_segments(session()).unwrap();
        let hook_store = Arc::clone(&store);
        install_transform_attempt_hook("fold_compose:undone-published-late", move || {
            let id = "undone-published-late";
            hook_store
                .append_history_segments(id, &[segment(3, 5, 8)])
                .unwrap();
            // A publication moves the row in the same write.
            let loaded = hook_store.load(id).unwrap();
            hook_store
                .commit(id, loaded.row_version, &loaded.core, &loaded.meta)
                .unwrap();
        });
        let mut window = body(&["m4", "m5", "m6", "n7"], anchor("m4", 2));
        if let Some(budget) = budget {
            window["history_budget_tokens"] = json!(budget);
        }
        let served = call(&handler, window).await;
        assert_eq!(served["status"], "ok", "{budget:?}: {served}");
        assert_eq!(served_mids(&served), ["m5", "m6", "n7"], "{budget:?}");
        assert_eq!(served["boundary"], anchor("m4", 2), "{budget:?}");
        let after = store.load_history_segments(session()).unwrap();
        assert_eq!(after, before, "{budget:?}");
    }
}

/// A fold that is not in use yet is found by the id of its last message and covers by number. Where
/// the consumer's array begins at another message than the one that the fold was numbered from, it
/// is dropped, and each message of the window is served.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_numbered_from_another_first_message_is_dropped_before_its_first_use() {
    for (window, kept) in [
        (&["m1", "m2", "m3", "m4", "m5", "m6"][..], Some(("m4", 2))),
        (&["m-1", "m0", "m1", "m2", "m3", "m4", "m5", "m6"][..], None),
        // The host took the first two away. By number the folds would cover all that is left.
        (&["m3", "m4", "m5", "m6"][..], None),
        // The first fold stands. The second one lost a message, and by number it would cover m5.
        (&["m1", "m2", "m4", "m5", "m6"][..], Some(("m2", 1))),
    ] {
        let (handler, store, _dir) = handler_for("moved-head");
        let before = ["m1", "m2", "m3", "m4", "m5", "m6"];
        let seen = call(&handler, body(&before, Value::Null)).await;
        assert_eq!(seen["boundary"], Value::Null, "no fold is in use yet");
        store
            .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
            .unwrap();
        let served = call(&handler, body(window, Value::Null)).await;
        assert_eq!(served["status"], "ok", "{served}");
        let segments = store.load_history_segments(session()).unwrap();
        if let Some((end, sequence)) = kept {
            let behind = window.iter().position(|mid| *mid == end).unwrap() + 1;
            assert_eq!(served["boundary"], anchor(end, sequence));
            assert_eq!(served_mids(&served), window[behind..]);
            assert_eq!(segments.last().map(|fold| fold.sequence), Some(sequence));
        } else {
            assert_eq!(served["boundary"], Value::Null);
            assert_eq!(served_mids(&served), window);
            assert!(segments.is_empty());
        }
    }
}

/// An extension of Pi can leave a message out of the array, and every number behind it goes down by
/// one. A published fold that held the message would then cover the one behind its end, which no
/// summary tells, and the next chunk would start behind that one. The folds ahead of it stay.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_that_a_message_left_does_not_cover_the_message_behind_it() {
    let one = [segment(3, 5, 7)];
    let two = [segment(3, 5, 6), segment(4, 7, 9)];
    for (published, window, kept, behind) in [
        (
            &one[..],
            &["m4", "m5", "m7", "m8", "m9"][..],
            2,
            &["m5", "m7", "m8", "m9"][..],
        ),
        // The number of m7 lies behind the window, and m7 is shown under another.
        (&one[..], &["m4", "m5", "m7"][..], 2, &["m5", "m7"][..]),
        (
            &two[..],
            &["m4", "m5", "m6", "m7", "m9", "m10"][..],
            3,
            &["m7", "m9", "m10"][..],
        ),
        (
            &one[..],
            &["m4", "m5", "m6", "m7", "m8", "m9"][..],
            3,
            &["m8", "m9"][..],
        ),
    ] {
        for suffix_follows in [true, false] {
            let (handler, store, _dir) = folded_as("left-by-a-message").await;
            // Each message that a run reads was in a request.
            let seen = ["m4", "m5", "m6", "m7", "m8", "m9"];
            call(&handler, body(&seen, anchor("m4", 2))).await;
            store.append_history_segments(session(), published).unwrap();
            let mut request = body(window, anchor("m4", 2));
            request["suffix_follows"] = json!(suffix_follows);
            let served = call(&handler, request).await;
            assert_eq!(served["status"], "ok", "{window:?} {served}");
            let stored = store.load_history_segments(session()).unwrap();
            assert_eq!(stored.last().map(|fold| fold.sequence), Some(kept));
            let mids = served_mids(&served);
            assert!(mids.ends_with(&behind.iter().map(|mid| mid.to_string()).collect::<Vec<_>>()));
            // Behind a window that a suffix follows, what is published is put to use at once.
            if suffix_follows {
                assert_eq!(mids, behind, "{window:?}");
            }
        }
    }
}

/// A removal that comes behind eight conflicts leaves the pass no retry, so its error reaches the
/// consumer. It names the removal, and the next pass serves.
#[tokio::test(flavor = "current_thread")]
async fn a_removal_on_the_last_retry_says_that_folds_no_longer_stood() {
    let id = "removed-on-the-last-retry";
    let (handler, store, _dir) = folded_as(id).await;
    store
        .append_history_segments(session(), &[segment(3, 5, 7)])
        .unwrap();
    let hook_store = Arc::clone(&store);
    let retries = crate::transform::MAX_CAS_RETRIES;
    let fired = arm_steps(id, move |count| {
        if count <= retries {
            bump(&hook_store, id);
        }
        count <= retries
    });
    let window = body(&["m4", "m5", "m7", "m8"], anchor("m4", 2));
    let refused = call(&handler, window.clone()).await;
    assert_eq!(fired.load(std::sync::atomic::Ordering::SeqCst), retries + 1);
    assert_eq!(refused["code"], "transform_failed", "{refused}");
    let message = refused["message"].as_str().unwrap();
    assert!(
        message.contains("no longer stood in the window"),
        "{message}"
    );
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 2);
    let served = call(&handler, window).await;
    assert_eq!(served_mids(&served), ["m5", "m7", "m8"], "{served}");
}

/// A compaction of the host can take as many messages away as it puts in front, so that the end of
/// a fold keeps its number. The new summary under that number is in no fold. Where the newest fold
/// ends on a message that is gone, the same is asked of the ones before it.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_made_ahead_of_a_compaction_does_not_cover_the_summary_that_took_its_place() {
    let plain = ["m1", "m2", "m3", "m4", "m5", "m6"];
    let two = vec![segment(1, 1, 2), segment(2, 3, 4)];
    let three = vec![segment(1, 1, 2), segment(2, 3, 4), segment(3, 5, 6)];
    // The numbers of the folds have gaps, and nothing is looked up for a number that is not there.
    let sparse = vec![segment(1, 1, 2), segment(1 << 52, 3, 4)];
    // It starts on a message without text, which has no block to name.
    let blank = vec![StoredHistorySegment {
        start_message_id: String::new(),
        ..segment(1, 1, 4)
    }];
    let replaced = ["c1", "s1", "m3", "m4", "m5", "m6"];
    for (before, folds, host, kept) in [
        (plain, &two, replaced, None),
        (plain, &blank, replaced, None),
        (plain, &three, ["c1", "s1", "m3", "m4", "m7", "m8"], None),
        (plain, &sparse, plain, Some(1 << 52)),
        // The summary was there when the fold was made.
        (replaced, &blank, replaced, Some(1)),
        // The same undo behind the beginning that the folds were made of.
        (plain, &three, ["m1", "m2", "m3", "m4", "m7", "m8"], Some(2)),
    ] {
        let starts_blockless = folds[0].start_message_id.is_empty();
        let window = |mids: &[&str]| {
            let mut body = body(mids, Value::Null);
            for message in body["messages"].as_array_mut().unwrap() {
                if message["mid"] == "c1" || (starts_blockless && message["mid"] == "m1") {
                    message["ck"]["content"] = json!([]);
                }
                if message["mid"] == "s1" {
                    message["ck"]["meta"]["summary"] = json!(true);
                }
            }
            body
        };
        let (handler, store, _dir) = handler_for("compaction-in-place");
        let seen = call(&handler, window(&before)).await;
        assert_eq!(seen["boundary"], Value::Null, "no fold is in use yet");
        store.replace_history_segments(session(), folds).unwrap();
        if starts_blockless {
            // Model a fenced publication of the blank-start segment, not an import.
            // It has no start block ID; only membership proof can distinguish the new summary.
            let identities = store.all_block_identities_for_test(session());
            assert!(before[..4].iter().all(|mid| identities.contains_key(*mid)));
            assert!(identities[before[0]].is_empty());
            let mut loaded = store.load(session()).unwrap();
            loaded.meta.history_identity_runs = vec![(1, 1)];
            store
                .commit(session(), loaded.row_version, &loaded.core, &loaded.meta)
                .unwrap();
        }
        let served = call(&handler, window(&host)).await;
        let stored = store.load_history_segments(session()).unwrap();
        if let Some(sequence) = kept {
            assert_eq!(served["boundary"], anchor("m4", sequence), "{served}");
            assert_eq!(served_mids(&served), host[4..]);
            assert_eq!(stored.last().map(|fold| fold.sequence), Some(sequence));
        } else {
            assert_eq!(served["boundary"], Value::Null, "{served}");
            assert_eq!(served_mids(&served), host);
            assert!(served["messages"].to_string().contains("text of s1"));
            assert!(stored.is_empty());
        }
    }
}

fn native_compaction(mid: &str) -> Value {
    json!({
        "info": { "id": mid, "role": "user" },
        "parts": [{ "type": "compaction", "auto": false }],
    })
}

fn native_summary(mid: &str) -> Value {
    json!({
        "info": { "id": mid, "role": "assistant", "summary": true, "finish": "stop" },
        "parts": [{ "type": "text", "text": format!("text of {mid}") }],
    })
}

fn native_rows(rows: &[Value], boundary: Value) -> Value {
    json!({
        "kind": "transform",
        "boundary": boundary,
        "serializer_profile": "opencode-aisdk",
        "provider_id": "anthropic",
        "session_id": session(),
        "render_config": "cfg0",
        "native_messages": rows,
    })
}

fn native_served(response: &Value) -> Vec<&str> {
    let served = response["native_messages"].as_array();
    served
        .unwrap_or_else(|| panic!("no native output: {response}"))
        .iter()
        .filter_map(|message| message["info"]["id"].as_str())
        .filter(|id| !id.starts_with("eidnara"))
        .collect()
}

async fn native_plugin_pass(handler: &Handler, host: &[Value]) -> Value {
    let mids: Vec<&str> = host
        .iter()
        .map(|row| row["info"]["id"].as_str().unwrap())
        .collect();
    let (at, boundary) = discovered(handler, &mids).await;
    call(handler, native_rows(&host[at..], boundary)).await
}

/// Coverage an earlier build numbered with the summary message left out: `c1` 1, `t1` 2, `t2` 3.
/// A window from its boundary keeps the fold. A `null` window numbers the summary 2 and `t2` 4,
/// so no anchor is at its ordinal, and the reset serves each message once.
#[tokio::test(flavor = "current_thread")]
async fn a_session_numbered_without_the_summary_keeps_its_fold_until_a_null_pass_resets_it() {
    let (handler, store, _dir) = handler_for("numbered-without-summary");
    let fold = StoredHistorySegment {
        start_message_id: String::new(),
        end_message_id: "t2#0".to_string(),
        ..segment(1, 1, 3)
    };
    store.replace_history_segments(session(), &[fold]).unwrap();
    let numbered = [
        native_compaction("c1"),
        native_user("t1"),
        native_user("t2"),
        native_user("t3"),
    ];
    let seeded = call(&handler, native_rows(&numbered, Value::Null)).await;
    assert_eq!(seeded["boundary"], anchor("t2", 1), "{seeded}");

    let host = [
        native_compaction("c1"),
        native_summary("s1"),
        native_user("t1"),
        native_user("t2"),
        native_user("t3"),
        native_user("t4"),
    ];
    // The consumer applied the answer that named the fold, so it declares that boundary.
    let declared = call(
        &handler,
        native_rows(&host[3..], seeded["boundary"].clone()),
    )
    .await;
    assert_eq!(declared["boundary"], anchor("t2", 1), "{declared}");
    assert_eq!(native_served(&declared), ["t3", "t4"]);

    let reset = call(&handler, native_rows(&host, Value::Null)).await;
    assert_eq!(reset.get("boundary"), Some(&Value::Null), "{reset}");
    assert_eq!(native_served(&reset), ["c1", "s1", "t1", "t2", "t3", "t4"]);
    assert!(store.load_history_segments(session()).unwrap().is_empty());
}

/// OpenCode's array behind a second compaction puts the new pair and the tail the first one's
/// tail shares with it ahead of the first pair. A segment that ended on the first summary would
/// anchor there, and the messages ahead of it would be in no request.
#[tokio::test(flavor = "current_thread")]
async fn an_answer_cut_at_the_summary_loses_nothing_behind_a_second_compaction() {
    let producer = Arc::new(ProducerState::default());
    let tail = r#"<history_segment start="3" end="10" title="tail arc" episode_type="feature" importance="60"><p1>what the tail did</p1><p2>tail</p2><p3>tail</p3><p4 /></history_segment></history_segments>"#;
    producer.outputs.lock().unwrap().push_back(
        history_summarizer_output(1, 2, "what the summary told")
            .replace("</history_segments>", tail)
            .replace("<unprocessed_from>3<", "<unprocessed_from>11<"),
    );
    let (handler, store, _dir) = handler_with_producer("cut-at-summary", &producer);
    let cap = crate::history_summarizer_archive::WINDOW_CAP_BLOCKS + 100;
    let mut host = vec![native_compaction("m1"), native_summary("m2")];
    host.extend((3..=cap).map(|n| native_user(&format!("m{n}"))));
    let mut first = native_rows(&host, Value::Null);
    first["usage"] =
        json!({ "current_total_input_tokens": 1_000, "context_limit_tokens": 200_000 });
    let first = call(&handler, first).await;
    assert_eq!(
        first["history_summarizer"]["reason"], "window_cap",
        "{first}"
    );
    let deadline = std::time::Instant::now() + TEST_WAIT_BUDGET;
    let stored = loop {
        let stored = store.load_history_segments(session()).unwrap();
        let summarizer = store.load(session()).unwrap().meta.history_summarizer;
        if !stored.is_empty() && summarizer.state == HistorySummarizerPhase::Idle {
            break stored;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "no segment was published"
        );
        tokio::time::sleep(TEST_WAIT_POLL).await;
    };
    producer.block_output.store(true, Ordering::SeqCst);
    let folded = native_plugin_pass(&handler, &host).await;
    assert_eq!(folded["action"], "HARD", "{folded}");

    let mut behind = vec![native_compaction("c2"), native_summary("s2")];
    behind.extend((11..=20).map(|n| native_user(&format!("m{n}"))));
    behind.extend([native_compaction("m1"), native_summary("m2")]);
    behind.extend((21..=24).map(|n| native_user(&format!("m{n}"))));
    let served = native_plugin_pass(&handler, &behind).await;
    let mut expected = vec!["c2".to_string(), "s2".to_string()];
    expected.extend(mids(11..=20));
    expected.push("m1".to_string());
    expected.extend(mids(21..=24));
    assert_eq!(native_served(&served), expected);

    let prompts = producer.prompts.lock().unwrap();
    assert!(prompts[0].contains("text of m2\n"), "{}", prompts[0]);

    let stored: Vec<_> = stored
        .iter()
        .map(|row| {
            (
                row.start_message,
                row.end_message,
                row.end_message_id.as_str(),
                row.p1.as_deref(),
            )
        })
        .collect();
    let p1 = "what the summary told\n\nwhat the tail did";
    assert_eq!(stored, [(1, 10, "m10#0", Some(p1))]);
}

#[tokio::test(flavor = "current_thread")]
async fn a_compaction_ahead_of_the_first_render_of_a_segment_loses_no_message() {
    for (id, end, kept_from, raced) in [
        ("moved-earlier", 6, 5, false),
        ("moved-later", 3, 5, false),
        ("moved-raced", 6, 5, true),
        // Two messages went and two came: the end stands where it stood, and the summary is told nowhere else.
        ("kept-its-number", 6, 3, false),
    ] {
        let (handler, store, _dir) = handler_for(id);
        let typed: Vec<Value> = (1..=8).map(|n| native_user(&format!("m{n}"))).collect();
        let first = call(&handler, native_rows(&typed, Value::Null)).await;
        assert_eq!(first["boundary"], Value::Null, "{first}");
        let published = StoredHistorySegment {
            end_message_id: "m6#0".to_string(),
            ..segment(1, 1, end)
        };
        store
            .append_history_segments(session(), &[published])
            .unwrap();
        let mut host = vec![native_compaction("c1"), native_summary("s1")];
        host.extend((kept_from..=9).map(|n| native_user(&format!("m{n}"))));
        let hook_store = Arc::clone(&store);
        install_transform_attempt_hook(id, move || {
            if raced {
                bump(&hook_store, id);
            }
        });
        let behind = call(&handler, native_rows(&host, Value::Null)).await;
        assert_eq!(behind["status"], "ok", "{id}: {behind}");
        let mut expected = vec!["c1".to_string(), "s1".to_string()];
        expected.extend(mids(kept_from..=9));
        assert_eq!(native_served(&behind), expected);
        assert_eq!(behind["boundary"], Value::Null, "{behind}");
        assert!(store.load_history_segments(session()).unwrap().is_empty());
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_second_compaction_that_moves_an_unrendered_end_serves_each_message_once() {
    // An undo can take the end of the newest one away as well. The one before it has moved all the same.
    for undone in [false, true] {
        let (handler, store, _dir) = handler_for("declared-moved");
        let fold = StoredHistorySegment {
            start_message_id: String::new(),
            end_message_id: "m2#0".to_string(),
            ..segment(1, 1, 4)
        };
        let mut host = vec![native_compaction("c1"), native_summary("s1")];
        host.extend((1..=8).map(|n| native_user(&format!("m{n}"))));
        call(&handler, native_rows(&host, Value::Null)).await;
        store.append_history_segments(session(), &[fold]).unwrap();
        store.arm_soft_refresh(session()).unwrap();
        let rendered = call(&handler, native_rows(&host, Value::Null)).await;
        assert_eq!(rendered["boundary"], anchor("m2", 1), "{rendered}");
        let mut published = vec![StoredHistorySegment {
            start_message_id: "m3#0".to_string(),
            end_message_id: "m5#0".to_string(),
            ..segment(2, 5, 7)
        }];
        if undone {
            published.push(StoredHistorySegment {
                start_message_id: "m6#0".to_string(),
                end_message_id: "m7#0".to_string(),
                ..segment(3, 8, 9)
            });
        }
        store
            .append_history_segments(session(), &published)
            .unwrap();
        store.arm_soft_refresh(session()).unwrap();

        let mut behind = vec![native_compaction("c2"), native_summary("s2")];
        behind.extend((2..=3).map(|n| native_user(&format!("m{n}"))));
        behind.extend([native_compaction("c1"), native_summary("s1")]);
        behind.extend((4..=6).map(|n| native_user(&format!("m{n}"))));
        let last = if undone { "n7" } else { "m7" };
        behind.push(native_user(last));
        // The consumer applied the answer that named m2, so its window begins there.
        let served = call(
            &handler,
            native_rows(&behind[2..], rendered["boundary"].clone()),
        )
        .await;
        assert_eq!(native_served(&served), ["m3", "c1", "m4", "m5", "m6", last]);
        assert_eq!(served["boundary"], anchor("m2", 1), "{served}");
        assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_segment_whose_end_kept_its_ordinal_is_folded_behind_a_summary() {
    let (handler, store, _dir) = handler_for("end-kept");
    let host = [
        native_compaction("c1"),
        native_summary("s1"),
        native_user("t1"),
        native_user("t2"),
        native_user("t3"),
    ];
    call(&handler, native_rows(&host, Value::Null)).await;
    let published = StoredHistorySegment {
        start_message_id: String::new(),
        end_message_id: "t2#0".to_string(),
        ..segment(1, 1, 4)
    };
    store
        .append_history_segments(session(), &[published])
        .unwrap();
    store.arm_soft_refresh(session()).unwrap();
    let folded = call(&handler, native_rows(&host, Value::Null)).await;
    assert_eq!(folded["boundary"], anchor("t2", 1), "{folded}");
    assert_eq!(native_served(&folded), ["t3"]);
}

#[tokio::test(flavor = "current_thread")]
async fn a_kept_summary_that_shares_a_completed_call_with_a_later_message_fails_the_pass() {
    let rows = |later_call: &str| {
        let tool = |call: &str| {
            json!({
                "type": "tool", "tool": "read", "callID": call,
                "state": { "status": "completed", "input": {}, "output": "done" }
            })
        };
        let mut summary = native_summary("s1");
        let parts = summary["parts"].as_array_mut().unwrap();
        parts.push(tool("call-shared"));
        let info = json!({ "id": "a1", "role": "assistant" });
        let later = json!({ "info": info, "parts": [tool(later_call)] });
        [native_compaction("c1"), summary, later, native_user("t1")]
    };
    for is_in_use in [false, true] {
        let (handler, store, _dir) = handler_for("shared-call");
        call(&handler, native_rows(&[native_user("t1")], Value::Null)).await;
        let published = StoredHistorySegment {
            start_message_id: "t1#0".to_string(),
            end_message_id: "t1#0".to_string(),
            ..segment(1, 1, 1)
        };
        store
            .append_history_segments(session(), &[published])
            .unwrap();
        if is_in_use {
            let window = [native_user("t1"), native_user("t2")];
            let used = call(&handler, native_rows(&window, Value::Null)).await;
            assert_eq!(used["boundary"], anchor("t1", 1), "{used}");
        }
        let before = durable(&store);
        let refused = call(&handler, native_rows(&rows("call-shared"), Value::Null)).await;
        assert_eq!(refused["code"], "transform_failed", "{refused}");
        let message = refused["message"].as_str().unwrap();
        assert!(message.contains("tool_result"), "{message}");
        assert_eq!(durable(&store), before, "{is_in_use}");
        let served = call(&handler, native_rows(&rows("call-later"), Value::Null)).await;
        assert_eq!(native_served(&served), ["c1", "s1", "a1", "t1"], "{served}");
        assert!(store.load_history_segments(session()).unwrap().is_empty());
    }
}

/// A null window in which no fold stands removes them all. One that a later check of its form refuses
/// removes none, as one that the projection refuses.
#[tokio::test(flavor = "current_thread")]
async fn a_window_with_a_reserved_id_resets_nothing() {
    let (handler, store, _dir) = folded().await;
    let before = durable(&store);
    let reserved = format!("{}1", crate::transform::RESERVED_ID_PREFIX);
    let refused = call(&handler, body(&["x1", &reserved], Value::Null)).await;
    assert_eq!(refused["status"], "error", "{refused}");
    assert_eq!(durable(&store), before, "{refused}");
    assert!(!store.load(session()).unwrap().core.reconcile_pending);
    let reset = call(&handler, body(&["x1", "x2"], Value::Null)).await;
    assert_eq!(reset["boundary"], Value::Null, "{reset}");
    assert!(store.load_history_segments(session()).unwrap().is_empty());
}

/// A switched request can be another conversation's array, so even a repeat keeps the fold
/// intact. A subsequent request without the switch still sees the same inserted member and cuts.
#[tokio::test(flavor = "current_thread")]
async fn a_switched_session_keeps_a_disproved_fold_until_the_switch_ends() {
    for is_sent_again in [false, true] {
        let (handler, store, _dir) = folded().await;
        let mut loaded = store.load(session()).unwrap();
        // Model local publications of the two ranges whose members the first pass recorded.
        loaded.meta.history_identity_runs = vec![(1, 2)];
        let epoch = loaded.meta.revert_epoch;
        store
            .commit(session(), loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
        // m4, the end of the fold in use, has its own number, since n came in for m3.
        let mut reverted = body(&["m2", "n", "m4", "m5"], anchor("m2", 1));
        let mut switched = reverted.clone();
        switched["lineage_switched"] = json!(true);
        switched["descent_edge_id"] = json!(1);
        switched["prior_conversation_key"] = json!("prior");
        switched["prior_epoch"] = json!(1);
        switched["new_epoch"] = json!(2);
        switched["constituents"] = json!([["prior", session(), 2]]);
        let waits = call(&handler, switched.clone()).await;
        assert_eq!(waits["reconcile_pending"], true, "{waits}");
        assert_eq!(
            waits["history_summarizer"]["no_fire"], "reconcile_pending",
            "{waits}"
        );
        assert_eq!(served_mids(&waits), ["n", "m4", "m5"], "{waits}");
        assert_eq!(store.load_history_segments(session()).unwrap().len(), 2);
        assert_eq!(store.load(session()).unwrap().meta.revert_epoch, epoch);

        let waits = if is_sent_again {
            let again = call(&handler, switched).await;
            assert_eq!(again["reconcile_pending"], true, "{again}");
            assert_eq!(store.load_history_segments(session()).unwrap().len(), 2);
            assert_eq!(store.load(session()).unwrap().meta.revert_epoch, epoch);
            again
        } else {
            waits
        };
        reverted["boundary"] = waits["boundary"].clone();
        let folded = call(&handler, reverted).await;
        assert_eq!(folded["action"], "HARD", "{folded}");
        assert_eq!(served_mids(&folded), ["n", "m4", "m5"], "{folded}");
        assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
        assert_eq!(store.load(session()).unwrap().meta.revert_epoch, epoch + 1);
    }
}

/// Where the ranges are out of order, a fold behind the one that stays can be the only one that tells of
/// messages ahead of it. The pass fails, and the harness sends its own array.
#[tokio::test(flavor = "current_thread")]
async fn a_revert_over_ranges_out_of_order_removes_no_fold() {
    let (handler, store, _dir) = folded().await;
    store
        .append_history_segments(session(), &[segment(3, 5, 6)])
        .unwrap();
    store
        .with_fenced_conn_for_test(|conn| {
            conn.execute(
                "UPDATE history_segments SET start_message = 1 WHERE sequence = 3",
                [],
            )
        })
        .unwrap();
    let refused = call(&handler, body(&["m2", "n3"], anchor("m2", 1))).await;
    assert_eq!(refused["code"], "transform_failed", "{refused}");
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 3);
}

/// m3 left from under the fold in use. By the numbers of the fold ahead of it m5 would take the place of
/// m4, and no request would hold it.
#[tokio::test(flavor = "current_thread")]
async fn a_null_window_that_a_covered_message_left_folds_from_the_older_segment() {
    let (handler, store, _dir) = folded_as("older-anchor").await;
    let served = call(&handler, body(&["m1", "m2", "m4", "m5"], Value::Null)).await;
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(served["boundary"], anchor("m2", 1), "{served}");
    assert_eq!(served_mids(&served), ["m4", "m5"], "{served}");
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn a_corrupt_stored_range_drops_no_segment() {
    // With m2 in the window, the healthy segment has moved as well.
    for (id, kept_from) in [("corrupt-end", 3), ("corrupt-end-and-a-move", 2)] {
        let (handler, store, _dir) = handler_for(id);
        let typed: Vec<Value> = (1..=6).map(|n| native_user(&format!("m{n}"))).collect();
        call(&handler, native_rows(&typed, Value::Null)).await;
        let published = [(1, 1, 2, "m2#0"), (2, 3, 4, "m4#0")].map(|(seq, start, end, id)| {
            let end_message_id = id.to_string();
            StoredHistorySegment {
                end_message_id,
                ..segment(seq, start, end)
            }
        });
        store
            .append_history_segments(session(), &published)
            .unwrap();
        store
            .with_fenced_conn_for_test(|conn| {
                conn.execute(
                    "UPDATE history_segments SET end_message = -1 WHERE sequence = 2",
                    [],
                )
            })
            .unwrap();
        let mut host = vec![native_compaction("c1"), native_summary("s1")];
        host.extend((kept_from..=6).map(|n| native_user(&format!("m{n}"))));
        let refused = call(&handler, native_rows(&host, Value::Null)).await;
        assert_eq!(refused["code"], "transform_failed", "{refused}");
        let ends = store.history_segment_ends(session()).unwrap().unwrap();
        assert_eq!((ends.0.sequence, ends.1.sequence), (1, 2));
    }
}

/// Binds the route once more under a list that cannot be read, so that every tool is transient on it.
fn list_every_tool(handler: &Handler, dir: &tempfile::TempDir) {
    bind_with(handler, dir, crate::transient::TransientTools::every());
}

fn bind_with(
    handler: &Handler,
    dir: &tempfile::TempDir,
    transient_tools: crate::transient::TransientTools,
) {
    let mut bound = binding(dir.path().join("project").to_str().unwrap(), session());
    bound.config = DaemonConfig {
        transient_tools,
        ..default_test_config()
    };
    handler.bind_route(test_route(7), bound);
}

/// The digests that the store holds of the blocks of the message `mid`.
fn digests_of(store: &MemoryStore, mid: &str) -> Option<Vec<String>> {
    let mut stored = store.all_block_identities_for_test(session());
    let blocks = stored.remove(mid)?.into_iter();
    Some(blocks.map(|block| block.byte_fingerprint).collect())
}

/// A listed tool changes nothing here but the word: a summary that is withheld is told by its own row, so what a later pass
/// needs to know of an answer is not kept of it ahead of its time.
#[tokio::test(flavor = "current_thread")]
async fn a_mid_turn_pass_keeps_the_identity_of_a_finished_summary() {
    for (id, finished, is_listed) in [
        ("mid-turn-summary", true, false),
        ("mid-turn-unfinished", false, false),
        ("mid-turn-summary-listed", true, true),
        ("mid-turn-unfinished-listed", false, true),
    ] {
        let (handler, store, dir) = handler_for(id);
        if is_listed {
            list_every_tool(&handler, &dir);
        }
        let mut summary = native_summary("s1");
        if !finished {
            summary["info"].as_object_mut().unwrap().remove("finish");
        }
        let mut rows = vec![native_compaction("c1"), summary, native_user("t1")];
        let mut request = native_rows(&rows, Value::Null);
        request["mid_turn"] = json!(true);
        let served = call(&handler, request).await;
        assert_eq!(served["status"], "ok", "{served}");
        assert_eq!(native_served(&served), ["c1", "s1", "t1"], "{id}");
        let held = identity_mids(&store);
        assert_eq!(held.contains(&"s1".to_string()), finished, "{id}: {held:?}");
        assert!(held.contains(&"t1".to_string()), "{id}: {held:?}");
        rows.push(native_user("t2"));
        call(&handler, native_rows(&rows, Value::Null)).await;
        let held = digests_of(&store, "s1").unwrap();
        assert_eq!(
            held == [kernel::TRANSIENT_DIGEST],
            is_listed,
            "{id}: {held:?}"
        );
    }
}

/// A withheld summary that comes in under a stored fold is as new as any message: a switched pass, which may not remove the
/// fold, leaves it unknown, so the first pass that may still sees that no run has read it.
#[tokio::test(flavor = "current_thread")]
async fn a_withheld_summary_under_a_fold_is_unknown_until_a_pass_can_remove_the_fold() {
    let (handler, store, dir) = handler_for("switched-summary");
    list_every_tool(&handler, &dir);
    store
        .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
        .unwrap();
    let whole: Vec<Value> = mids(1..=6).iter().map(|mid| native_user(mid)).collect();
    let first = call(&handler, native_rows(&whole, Value::Null)).await;
    assert_eq!(first["action"], "HARD", "{first}");
    let mut loaded = store.load(session()).unwrap();
    loaded.meta.history_identity_runs = vec![(1, 2)];
    store
        .commit(session(), loaded.row_version, &loaded.core, &loaded.meta)
        .unwrap();
    // The summary came in for m3, so the end of the fold in use has its own number.
    let rows = [
        native_user("m2"),
        native_summary("s1"),
        native_user("m4"),
        native_user("m5"),
    ];
    let mut behind = native_rows(&rows, anchor("m2", 1));
    let mut switched = behind.clone();
    switched["lineage_switched"] = json!(true);
    switched["descent_edge_id"] = json!(1);
    switched["prior_conversation_key"] = json!("prior");
    switched["prior_epoch"] = json!(1);
    switched["new_epoch"] = json!(2);
    switched["constituents"] = json!([["prior", session(), 2]]);
    let waits = call(&handler, switched).await;
    assert_eq!(native_served(&waits), ["s1", "m4", "m5"], "{waits}");
    assert_eq!(digests_of(&store, "s1"), None);
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 2);

    behind["boundary"] = waits["boundary"].clone();
    let folded = call(&handler, behind).await;
    assert_eq!(native_served(&folded), ["s1", "m4", "m5"], "{folded}");
    assert_eq!(store.load_history_segments(session()).unwrap().len(), 1);
}

/// Over a withheld summary that a published fold covers and no response has rendered, a change of its text is not seen. One
/// of a text that was stored ahead of the list is, and so is a text part more: each lets the fold go.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_over_a_withheld_summary_stands_over_an_edit_of_what_was_withheld() {
    for (id, is_listed_ahead, edit, stands) in [
        ("withheld-edited", true, "other words", true),
        ("stored-edited", false, "other words", false),
        ("withheld-longer", true, "one part more", false),
        // The list alone is no edit, whether it takes its first tool up or lets go of its last.
        ("stored-as-it-was", false, "", true),
        ("let-go", true, "let go", true),
    ] {
        let (handler, store, dir) = handler_for(id);
        if is_listed_ahead {
            list_every_tool(&handler, &dir);
        }
        let mut host = vec![native_compaction("c1"), native_summary("s1")];
        host.extend((1..=4).map(|n| native_user(&format!("m{n}"))));
        call(&handler, native_rows(&host, Value::Null)).await;
        let published = StoredHistorySegment {
            start_message_id: String::new(),
            end_message_id: "m2#0".to_string(),
            ..segment(1, 1, 4)
        };
        store
            .append_history_segments(session(), &[published])
            .unwrap();
        let epoch = store.load(session()).unwrap().meta.revert_epoch;
        match edit {
            "let go" => bind_with(&handler, &dir, crate::transient::TransientTools::default()),
            _ => list_every_tool(&handler, &dir),
        }
        let parts = host[1]["parts"].as_array_mut().unwrap();
        match edit {
            "" | "let go" => {}
            "one part more" => parts.push(json!({ "type": "text", "text": edit })),
            _ => parts[0]["text"] = json!(edit),
        }
        let served = call(&handler, native_rows(&host, Value::Null)).await;
        assert_eq!(served["status"], "ok", "{id}: {served}");
        let left = store.load_history_segments(session()).unwrap().len();
        assert_eq!(left, usize::from(stands), "{id}: {served}");
        let moved = store.load(session()).unwrap().meta.revert_epoch - epoch;
        assert_eq!(moved, u64::from(!stands), "{id}");
    }
}

#[test]
fn a_wrapup_counts_no_summary_and_no_blockless_message_as_left() {
    let rows = [
        native_compaction("c1"),
        native_summary("s1"),
        native_user("t1"),
    ]
    .map(Arc::new);
    let mut messages = crate::codec::opencode::derive_opencode_window(
        &rows,
        crate::transient::TransientTools::none(),
    )
    .unwrap();
    for (message, ordinal) in messages.iter_mut().zip(1..) {
        message.ordinal = ordinal;
    }
    let messages: Vec<_> = messages.into_iter().map(Arc::new).collect();
    assert!(!wrapup_has_remaining_messages(&messages, None, 3));
    assert!(wrapup_has_remaining_messages(&messages, None, 4));
    assert!(!wrapup_has_remaining_messages(&messages, Some(3), 4));
}

#[tokio::test(flavor = "current_thread")]
async fn a_moved_end_in_a_first_window_without_the_summary_loses_no_message() {
    let (handler, store, _dir) = handler_for("moved-no-summary");
    let mut host = vec![native_compaction("c1"), native_summary("s1")];
    host.extend((1..=8).map(|n| native_user(&format!("m{n}"))));
    call(&handler, native_rows(&host, Value::Null)).await;
    let published = StoredHistorySegment {
        end_message_id: "m4#0".to_string(),
        ..segment(1, 1, 6)
    };
    store
        .append_history_segments(session(), &[published])
        .unwrap();
    let behind = call(&handler, native_rows(&host[4..], Value::Null)).await;
    assert_eq!(native_served(&behind), ["m3", "m4", "m5", "m6", "m7", "m8"]);
}

/// Where the daemon does not fold, no stored segment is rendered. So a `null` window is not cut, though it shows
/// the ends of two of them, and one that shows no end resets nothing. The host here applied no answer and
/// offers no earlier output: it sends its array again, or another one that holds no message of a stored segment.
#[tokio::test(flavor = "current_thread")]
async fn a_null_pass_without_fold_authority_is_served_whole_and_keeps_the_stored_segments() {
    let whole = ["m1", "m2", "m3", "m4", "m5", "m6"];
    let folds = [segment(1, 1, 2), segment(2, 3, 4)];
    let compaction_off = DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    };
    for (state, config) in [
        ("no model", fold_authority_handler_tests::native_config()),
        ("compaction off", compaction_off),
    ] {
        for next in [&whole[..], &["x1", "x2"]] {
            let (handler, store, dir) = handler_for("no-fold-authority");
            let mut bound = binding(dir.path().join("project").to_str().unwrap(), session());
            bound.config = config.clone();
            bound.config.temporal_awareness = false;
            bound.config.inject_docs = false;
            handler.bind_route(test_route(7), bound);
            store.replace_history_segments(session(), &folds).unwrap();
            let first = call(&handler, body(&whole, Value::Null)).await;
            assert_eq!(first["committed"], true, "{state}: {first}");
            assert!(first["operations"].is_array(), "{state}: {first}");
            let mut before = durable(&store);
            assert_eq!(before.1.eidnara_folds, Some(false), "{state}");
            assert_eq!(before.2, folds, "{state}");

            let mut unapplied = body(next, Value::Null);
            unapplied["previous_output_revision"] = Value::Null;
            let sent = unapplied["messages"].as_array().unwrap();
            let sent: Vec<Value> = sent.iter().map(|message| message["ck"].clone()).collect();
            for time in ["second", "third"] {
                let case = format!("{state}, {next:?}, {time} pass");
                let served = call(&handler, unapplied.clone()).await;
                assert_eq!(served["status"], "ok", "{case}: {served}");
                assert_eq!(served.get("boundary"), Some(&Value::Null), "{case}");
                assert!(previous_keeps(&served).is_empty(), "{case}: {served}");
                let (own, live) = served["messages"].as_array().unwrap().split_at(2);
                assert_eq!(live, sent, "{case}");
                for region in own {
                    assert_eq!(region["meta"]["synthetic"], true, "{case}");
                    assert!(!region.to_string().contains("summary"), "{case}: {region}");
                }
                let after = durable(&store);
                assert_eq!(after.2, folds, "{case}");
                assert_eq!(after.1.revert_epoch, before.1.revert_epoch, "{case}");
                if time == "third" || next == whole {
                    assert_eq!(after, before, "{case}: a window sent again");
                }
                before = after;
            }
        }
    }
}

/// Registers an answer that differs from the rule that a declined pass changes no session state
/// (`docs/host-wire-protocol.md`, Section 7.10.4). A bind takes fold authority away while no other binding is open
/// and the summarizer is at rest. The first pass behind it resets the session, whatever its window shows, so the
/// boundary that it declares names nothing any more. The same pass once more changes nothing.
#[tokio::test(flavor = "current_thread")]
async fn registers_that_a_declined_pass_which_ends_fold_authority_resets_the_session() {
    let (handler, store, dir) = folded_as("fold-authority-ends").await;
    let mut bound = binding(dir.path().join("project").to_str().unwrap(), session());
    bound.config.compaction_enabled = false;
    bound.config.temporal_awareness = false;
    bound.config.inject_docs = false;
    handler.bind_route(test_route(7), bound);
    let before = durable(&store);
    assert_eq!(before.1.eidnara_folds, Some(true));
    assert_eq!(before.2.len(), 2);

    let declared = body(&["m4", "m5", "m6"], anchor("m4", 2));
    let resolved = resolution(&store, &declared).resolution;
    assert_eq!(resolved, Resolution::Normal);
    let answer = call(&handler, declared.clone()).await;
    assert_eq!(answer["status"], "boundary_unknown", "{answer}");
    assert_eq!(answer["committed"], false, "{answer}");
    assert!(answer.get("operations").is_none(), "{answer}");
    let after = durable(&store);
    assert!(after.0 > before.0);
    assert_eq!(after.1.eidnara_folds, Some(false));
    assert_eq!(after.1.revert_epoch, before.1.revert_epoch + 1);
    assert!(after.2.is_empty());

    let again = call(&handler, declared).await;
    assert_eq!(again["status"], "boundary_unknown", "{again}");
    assert_eq!(durable(&store), after);
}

/// Registers another answer that differs from the rule that a declined pass changes no session state
/// (`docs/host-wire-protocol.md`, Section 7.10.4). A pass under emergency pressure runs again where a segment is
/// published behind its first run. Where a suffix follows the window and that segment ends behind it, the second
/// run asks for the whole array, and what the first one stored stays.
#[tokio::test(flavor = "current_thread")]
async fn registers_that_a_pass_declined_by_its_second_run_keeps_what_the_first_one_stored() {
    let (handler, store, _dir) = folded_as("declined-by-second-run").await;
    let before = durable(&store);
    let stored_first = Arc::new(Mutex::new(None));
    let (hook_store, hook_first) = (Arc::clone(&store), Arc::clone(&stored_first));
    *handler.between_transform_and_prepare.lock().unwrap() = Some(Box::new(move || {
        let id = "declined-by-second-run";
        *hook_first.lock().unwrap() = Some(hook_store.load(id).unwrap());
        let late = [segment(3, 5, 10)];
        hook_store.append_history_segments(id, &late).unwrap();
        let mut loaded = hook_store.load(id).unwrap();
        // A publication moves this floor too, and the pass runs again where it finds it moved.
        loaded.meta.publication_floor_ordinal = Some(11);
        hook_store
            .commit(id, loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
    }));
    let mut window = body(&["m4", "m5", "m6", "m7", "m8"], anchor("m4", 2));
    window["suffix_follows"] = json!(true);
    window["usage"] =
        json!({ "current_total_input_tokens": 48_000, "context_limit_tokens": 50_000 });
    let answer = call(&handler, window).await;
    assert_eq!(answer["status"], "boundary_unknown", "{answer}");
    assert_eq!(answer["committed"], false, "{answer}");
    assert!(answer.get("operations").is_none(), "{answer}");
    let first = stored_first.lock().unwrap().take().unwrap();
    assert!(first.row_version > before.0);
    assert_ne!(first.meta.last_usage, before.1.last_usage);
    let after = durable(&store);
    assert_eq!(after.1.last_usage, first.meta.last_usage);
    assert_eq!(after.2[..2], before.2);
    assert_eq!(after.1.revert_epoch, before.1.revert_epoch);
}
