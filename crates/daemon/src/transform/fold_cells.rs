//! Each state of a session's stored folds against each kind of window, one cell for each pair.
//!
//! The session is `m1` to `m6`. The fold `F1` covers `m1` and `m2`, `F2` covers `m3` and `m4`, `F3` covers
//! `m5` and `m6`. Any other name is a message that no pass has seen: `s1` is a summary of the harness's own,
//! and `y1` is synthetic. A cell gives the harness's array with the sent window in brackets, and what the one
//! answer has to be. Behind the answer comes the request that a consumer sends next, from the boundary that it
//! was given and with one message more. In both, a message of the array is served or stands under a summary
//! that read it.
//!
//! A cell that fails does not stop the ones behind it, so one run tells the whole table.

use super::*;

/// What is stored when the request of a cell comes in. Each state but the first has seen `m1` to `m6`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    Nothing,
    /// `F1` and `F2`, and no pass has put one to use.
    Stored,
    /// `F2` is in use.
    InUse,
    /// `F2` is in use, and a run has stored `F3` behind it.
    Later,
    /// As [`Held::Later`], where the later fold covers `m6` alone and `m5` is in neither.
    LaterWithGap,
    /// `F3` is in use. This state has seen `m7` too.
    LaterInUse,
    /// `F2` was in use and is removed, and the pass that removed it never came to its own commit.
    Interrupted,
}

type Fold = Option<(&'static str, i64)>;

const F1: Fold = Some(("m2", 1));
const F2: Fold = Some(("m4", 2));
const F3: Fold = Some(("m6", 3));

#[derive(Debug, Clone, Copy)]
struct Cell {
    name: &'static str,
    /// The harness's array, the sent window in brackets. What stands behind them is a suffix that follows.
    array: &'static str,
    declares: Fold,
    /// The fold that the answer names.
    names: Fold,
    /// The sequences of the folds that are stored behind the answer.
    kept: &'static [i64],
    /// The first request is answered `boundary_unknown` and writes nothing.
    is_asked: bool,
}

fn cell(
    name: &'static str,
    array: &'static str,
    declares: Fold,
    names: Fold,
    kept: &'static [i64],
) -> Cell {
    Cell {
        name,
        array,
        declares,
        names,
        kept,
        is_asked: false,
    }
}

impl Cell {
    fn asked(self) -> Self {
        Self {
            is_asked: true,
            ..self
        }
    }

    /// The whole array and the part of it that is sent.
    fn parsed(&self) -> (Vec<&'static str>, std::ops::Range<usize>) {
        let words: Vec<&str> = self.array.split_whitespace().collect();
        let start = words.iter().position(|word| word.starts_with('['));
        let last = words.iter().position(|word| word.ends_with(']'));
        let array = words.iter().map(|word| word.trim_matches(['[', ']']));
        (array.collect(), start.unwrap()..last.unwrap() + 1)
    }

    /// The messages of `sent` that the answer serves: those behind the end of the fold that it names.
    fn served<'a>(&self, sent: &[&'a str]) -> Vec<&'a str> {
        let end = self.names.map(|(mid, _)| mid);
        let at = end.and_then(|end| sent.iter().position(|mid| *mid == end));
        let behind = &sent[at.map_or(0, |at| at + 1)..];
        behind
            .iter()
            .copied()
            .filter(|mid| !is_synthetic(mid))
            .collect()
    }

    /// The folds whose summaries the answer holds, the newest first: those up to the one that it names.
    fn summaries(&self) -> Vec<i64> {
        let newest = self.names.map_or(0, |(_, sequence)| sequence);
        let folds = self.kept.iter().rev().copied();
        folds.filter(|sequence| *sequence <= newest).collect()
    }

    /// The folds that a walk lists, the newest first, each with whether it is in use: those that the answer holds,
    /// of which the ones up to the newest that a request has declared are in use. A request that declares the fold in
    /// use has declared it; any other leaves what was declared when it came in, which is the fold in use of `state`.
    fn listed(&self, state: Held) -> Vec<(i64, bool)> {
        let declared = match state {
            Held::Nothing | Held::Stored => None,
            Held::LaterInUse => F3,
            _ => F2,
        };
        let declared = declared.map_or(i64::MIN, |(_, sequence)| sequence);
        let folds = self.summaries().into_iter();
        folds
            .map(|sequence| (sequence, sequence <= declared))
            .collect()
    }

    fn told(&self, faults: Faults) -> Option<String> {
        let Self { name, array, .. } = self;
        let faults = faults.0;
        (!faults.is_empty()).then(|| format!("{name}  {array}\n    {}", faults.join("\n    ")))
    }
}

fn is_synthetic(mid: &str) -> bool {
    mid.starts_with('y')
}

/// The messages that the run of a fold read. In [`Held::LaterWithGap`] the last one read `m6` alone.
fn read_by(sequence: i64) -> [&'static str; 2] {
    match sequence {
        1 => ["m1", "m2"],
        2 => ["m3", "m4"],
        _ => ["m5", "m6"],
    }
}

fn declared(fold: Fold) -> Value {
    fold.map_or(Value::Null, |(mid, sequence)| anchor(mid, sequence))
}

fn window(mids: &[&str], boundary: &Value, suffix_follows: bool) -> Value {
    let mut window = body(mids, boundary.clone());
    window["suffix_follows"] = json!(suffix_follows);
    for (message, mid) in window["messages"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(mids)
    {
        let meta = &mut message["ck"]["meta"];
        if mid.starts_with('s') {
            meta["summary"] = json!(true);
        } else if is_synthetic(mid) {
            meta["synthetic"] = json!(true);
        }
    }
    window
}

async fn holding(state: Held) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    holding_as("fold-cells", state).await
}

async fn holding_as(
    id: &'static str,
    state: Held,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir) = handler_for(id);
    if state == Held::Nothing {
        return (handler, store, dir);
    }
    let seen = ["m1", "m2", "m3", "m4", "m5", "m6"];
    let first = call(&handler, body(&seen, Value::Null)).await;
    assert_eq!(first["boundary"], Value::Null, "no fold is stored: {first}");
    let folds = [segment(1, 1, 2), segment(2, 3, 4)];
    store.replace_history_segments(session(), &folds).unwrap();
    prove_folds(&store, 2);
    if state == Held::Stored {
        return (handler, store, dir);
    }
    let used = call(&handler, body(&seen, Value::Null)).await;
    assert_eq!(used["boundary"], declared(F2), "F2 is in use: {used}");
    // The consumer applied that answer: its next request declares F2, and from then on a walk lists it as in use.
    let held = call(&handler, body(&seen[3..], declared(F2))).await;
    assert_eq!(held["boundary"], declared(F2), "F2 is declared: {held}");
    if state == Held::InUse {
        return (handler, store, dir);
    }
    if state == Held::Interrupted {
        let version = store.load(session()).unwrap().row_version;
        store
            .truncate_history_segments_for_revert(session(), 1, version)
            .unwrap();
        let mut loaded = store.load(session()).unwrap();
        loaded.core.reconcile_pending = true;
        store
            .commit(session(), loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
        drop(handler);
        drop(store);
        let (handler, store) = reopened(&dir).await;
        return (handler, store, dir);
    }
    let start = if state == Held::LaterWithGap { 6 } else { 5 };
    store
        .append_history_segments(session(), &[segment(3, start, 6)])
        .unwrap();
    prove_folds(&store, 3);
    if state == Held::LaterInUse {
        store.arm_soft_refresh(session()).unwrap();
        let sent = window(&["m4", "m5", "m6", "m7"], &declared(F2), false);
        let used = call(&handler, sent).await;
        assert_eq!(used["boundary"], declared(F3), "F3 is in use: {used}");
        let held = call(&handler, window(&["m6", "m7"], &declared(F3), false)).await;
        assert_eq!(held["boundary"], declared(F3), "F3 is declared: {held}");
    }
    (handler, store, dir)
}

// The fake writer above uses messages whose identities the first pass stored.
fn prove_folds(store: &MemoryStore, last: i64) {
    let mut loaded = store.load(session()).unwrap();
    loaded.meta.history_identity_runs = vec![(1, last)];
    store
        .commit(session(), loaded.row_version, &loaded.core, &loaded.meta)
        .unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn imported_folds_keep_their_unchanged_untracked_members() {
    for (id, boundary, mids) in [
        (
            "seed-then-null",
            Value::Null,
            &["m1", "m2", "m3", "m4", "m5"][..],
        ),
        (
            "seed-then-older",
            declared(F1),
            &["m2", "m3", "m4", "m5"][..],
        ),
    ] {
        let (handler, store, _dir) = handler_for(id);
        let folds = [segment(1, 1, 2), segment(2, 3, 4)];
        store
            .apply_authority_state_sync(memory_store::ModuleStateSyncRequest {
                session_id: session(),
                project_path: "git:test",
                shadow_generation: 0,
                expected_shadow_seq: 0,
                seed_boundary_id: Some("m4#0"),
                drop_seeds: &[],
                drop_seed_skipped: 0,
                pending_agent_drops: &[],
                pending_agent_drops_skipped: 0,
                user_hint_seeds: &[],
                auto_search_hint_skipped: 0,
                user_hints_replace_session: false,
                note_nudge_anchors: None,
                todo_synthetic_anchor: None,
                todo_synthetic_anchor_present: false,
                emergency_latches: None,
                pending_compaction_marker: None,
                deferred_execute_state: None,
                channel2_nudge_state: None,
                strip_seeds: &[],
                strip_seed_skipped: 0,
                reasoning_cleared_through_tag: None,
                history_segments: &folds,
                workspace: None,
                workspace_present: false,
                last_todo_state: None,
                project_memory_epoch: None,
                acked_watermarks: json!({}),
            })
            .unwrap();
        let aligned = call(&handler, body(&["m4", "m5"], declared(F2))).await;
        assert_eq!(aligned["boundary"], declared(F2), "{aligned}");
        let ids = identity_mids(&store);
        assert!(ids.iter().any(|mid| mid == "m4"), "{ids:?}");
        assert!(!ids.iter().any(|mid| mid == "m3"), "{ids:?}");
        let before = durable(&store);
        let refreshed = call(&handler, body(mids, boundary)).await;
        assert_eq!(refreshed["boundary"], declared(F2), "{refreshed}");
        assert_eq!(durable(&store).2, before.2, "{id}");
        assert_eq!(
            durable(&store).1.revert_epoch,
            before.1.revert_epoch,
            "{id}"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_provisional_tail_keeps_the_identity_that_a_fold_already_read() {
    let (handler, store, _dir) = handler_for("covered-provisional");
    let with_assistant = |mids: &[&str], boundary| {
        let mut request = body(mids, boundary);
        let at = mids.iter().position(|&mid| mid == "m4").unwrap();
        request["messages"][at]["ck"]["role"] = json!("assistant");
        request
    };
    let all = ["m1", "m2", "m3", "m4", "m5"];
    call(&handler, with_assistant(&all, Value::Null)).await;
    store
        .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
        .unwrap();
    prove_folds(&store, 2);
    let rendered = call(&handler, with_assistant(&all, Value::Null)).await;
    assert_eq!(rendered["boundary"], declared(F2), "{rendered}");
    let before = durable(&store);
    let mut provisional = with_assistant(&["m4", "m5"], declared(F2));
    provisional["mid_turn"] = json!(true);
    let answer = call(&handler, provisional).await;
    assert_eq!(answer["status"], "ok", "{answer}");
    assert!(identity_mids(&store).iter().any(|mid| mid == "m4"));
    let answer = call(
        &handler,
        with_assistant(&["m2", "m3", "m4", "m5"], declared(F1)),
    )
    .await;
    assert_eq!(answer["boundary"], declared(F2), "{answer}");
    assert_eq!(durable(&store).2, before.2);
    assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch);

    let replacement = call(
        &handler,
        with_assistant(&["m2", "x", "m4", "m5"], declared(F1)),
    )
    .await;
    assert_eq!(replacement["boundary"], declared(F1), "{replacement}");
    assert_eq!(durable(&store).2.len(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn a_no_survivor_reset_refuses_disordered_ranges_without_writing() {
    for (id, disordered) in [("reset-disordered", true), ("reset-ordered-control", false)] {
        let (handler, store, _dir) = holding_as(id, Held::InUse).await;
        store.with_fenced_conn_for_test(|conn| {
            if disordered {
                conn.execute(
                    "UPDATE history_segments SET start_message = 1 WHERE session_id = ?1 AND sequence = 2",
                    rusqlite::params![session()],
                )?;
            }
            conn.execute(
                "INSERT INTO chunk_transcripts
                    (session_id, history_segment_seq, start_ordinal, end_ordinal, created_at_ms, transcript_deflate)
                 VALUES (?1, 2, 3, 4, 0, X'0102')",
                rusqlite::params![session()],
            )?;
            Ok(())
        }).unwrap();
        let transcript = || {
            store
                .with_fenced_conn_for_test(|conn| {
                    conn.query_row(
                "SELECT MAX(transcript_deflate) FROM chunk_transcripts WHERE session_id = ?1",
                rusqlite::params![session()],
                |row| row.get::<_, Option<Vec<u8>>>(0),
            )
                })
                .unwrap()
        };
        let before = durable(&store);
        assert_eq!(transcript(), Some(vec![1, 2]));
        let request = body(&["x", "m2", "m3", "m4"], Value::Null);
        assert_eq!(
            resolution(&store, &request).resolution,
            crate::window_coverage::Resolution::Revert {
                keep_through_seq: None
            }
        );
        let answer = call(&handler, request).await;
        if disordered {
            assert_eq!(answer["code"], "transform_failed", "{answer}");
            assert_eq!(durable(&store), before);
            assert_eq!(transcript(), Some(vec![1, 2]));
        } else {
            assert_eq!(answer["boundary"], Value::Null, "{answer}");
            assert_eq!(served_mids(&answer), ["x", "m2", "m3", "m4"], "{answer}");
            assert!(durable(&store).2.is_empty());
            assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch + 1);
            assert_eq!(transcript(), None);
        }
    }
}

/// The parent of a session can become known once summaries of it are in use, and they go then. Where their
/// ranges are out of order the pass fails and nothing goes, as ahead of each removal that no user asked for.
/// The declared fold is the one in use, so no other question of the pass reads the ranges ahead of it.
#[tokio::test(flavor = "current_thread")]
async fn a_session_known_late_as_a_subagents_loses_no_disordered_ranges() {
    for (id, disordered) in [
        ("late-parent-disordered", true),
        ("late-parent-ordered-control", false),
    ] {
        let (handler, store, _dir) = holding_as(id, Held::InUse).await;
        if disordered {
            store
                .with_fenced_conn_for_test(|conn| {
                    conn.execute(
                        "UPDATE history_segments SET start_message = 1 WHERE session_id = ?1 AND sequence = 2",
                        rusqlite::params![session()],
                    )
                })
                .unwrap();
        }
        let before = durable(&store);
        let mut request = body(&["m4", "m5"], declared(F2));
        assert_eq!(
            resolution(&store, &request).resolution,
            crate::window_coverage::Resolution::Normal
        );
        request["is_subagent"] = json!(true);
        let answer = call(&handler, request).await;
        if disordered {
            assert_eq!(answer["code"], "transform_failed", "{answer}");
            assert_eq!(durable(&store), before);
        } else {
            // The boundary that the request names is gone with the reset.
            assert_eq!(answer["status"], "boundary_unknown", "{answer}");
            assert_eq!(answer["committed"], false, "{answer}");
            assert!(durable(&store).2.is_empty());
            assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch + 1);
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_live_message_in_a_rendered_range_gap_is_served_raw() {
    for (id, declared, holds_end) in [
        ("gap-null-end", Value::Null, true),
        ("gap-null-no-end", Value::Null, false),
        ("gap-older-end", declared(F1), true),
        ("gap-older-no-end", declared(F1), false),
    ] {
        let (handler, store, _dir) = handler_for(id);
        let mut whole = body(
            &["m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8"],
            Value::Null,
        );
        whole["messages"][2]["ck"]["content"] = json!([]);
        let first = call(&handler, whole.clone()).await;
        assert_eq!(first["status"], "ok", "{id}: {first}");
        store
            .replace_history_segments(
                session(),
                &[segment(1, 1, 2), segment(2, 4, 5), segment(3, 6, 7)],
            )
            .unwrap();
        prove_folds(&store, 3);
        let folded = call(&handler, whole).await;
        assert_eq!(folded["boundary"], anchor("m7", 3), "{id}: {folded}");
        assert!(identity_mids(&store).iter().any(|mid| mid == "m8"));
        let names = ["m1", "m2", "m8", "m4", "m5", "m6", "m7"];
        let start = usize::from(!declared.is_null());
        let end = names.len() - usize::from(!holds_end);
        let answer = call(&handler, body(&names[start..end], declared)).await;
        assert_eq!(answer["boundary"], anchor("m2", 1), "{id}: {answer}");
        assert_eq!(served_mids(&answer), &names[2..end], "{id}: {answer}");
        assert_eq!(durable(&store).2.len(), 1, "{id}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn an_opencode_step_only_row_does_not_disprove_a_fold() {
    for (id, steps_at_first_fold) in [("steps-after-fold", false), ("steps-at-fold", true)] {
        let (handler, store, _dir) = handler_for(id);
        let request = |parts: Value, config: &str| {
            let mut window = native_rows(
                &[
                    native_user("m1"),
                    native_user("m2"),
                    json!({ "info": { "id": "m3", "role": "assistant" }, "parts": parts }),
                    native_user("m4"),
                    native_user("m5"),
                    native_user("m6"),
                ],
                Value::Null,
            );
            window["render_config"] = json!(config);
            window
        };
        let empty = json!([]);
        let steps = json!([{ "type": "step-finish", "reason": "stop" }]);
        let seen = call(&handler, request(empty.clone(), "cfg0")).await;
        assert_eq!(seen["status"], "ok", "{id}: {seen}");
        assert_eq!(seen["boundary"], Value::Null, "{id}: {seen}");
        store
            .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 4, 5)])
            .unwrap();
        prove_folds(&store, 2);
        store
            .with_fenced_conn_for_test(|conn| {
                conn.execute(
                    "INSERT INTO chunk_transcripts
                       (session_id, history_segment_seq, start_ordinal, end_ordinal, created_at_ms, transcript_deflate)
                     VALUES (?1, 2, 4, 5, 0, X'0102')",
                    [session()],
                )?;
                Ok(())
            })
            .unwrap();
        let transcript = || {
            store
                .with_fenced_conn_for_test(|conn| {
                    conn.query_row(
                        "SELECT MAX(transcript_deflate) FROM chunk_transcripts WHERE session_id = ?1 AND history_segment_seq = 2",
                        [session()],
                        |row| row.get::<_, Option<Vec<u8>>>(0),
                    )
                })
                .unwrap()
        };
        let before = durable(&store);
        let first_parts = if steps_at_first_fold {
            json!([{ "type": "step-start" }])
        } else {
            empty
        };
        let folded = call(&handler, request(first_parts, "cfg-step-gap")).await;
        assert_eq!(folded["action"], "HARD", "{id}: {folded}");
        assert_eq!(folded["boundary"], anchor("m5", 2), "{id}: {folded}");
        let stepped = call(&handler, request(steps.clone(), "cfg-step-gap")).await;
        assert_eq!(stepped["boundary"], anchor("m5", 2), "{id}: {stepped}");
        assert_eq!(native_served(&stepped), ["m6"], "{id}: {stepped}");
        assert_eq!(durable(&store).2, before.2, "{id}");
        assert_eq!(
            durable(&store).1.revert_epoch,
            before.1.revert_epoch,
            "{id}"
        );
        assert_eq!(transcript(), Some(vec![1, 2]), "{id}");

        let mut mixed = steps;
        mixed
            .as_array_mut()
            .unwrap()
            .push(json!({ "type": "text", "text": "visible words in the gap" }));
        let cut = call(&handler, request(mixed, "cfg-step-gap")).await;
        assert_eq!(cut["boundary"], declared(F1), "{id}: {cut}");
        assert_eq!(native_served(&cut), ["m3", "m4", "m5", "m6"], "{id}: {cut}");
        assert!(
            cut["native_messages"]
                .to_string()
                .contains("visible words in the gap"),
            "{id}: {cut}"
        );
        assert_eq!(durable(&store).2.as_slice(), &before.2[..1], "{id}");
        assert_eq!(
            durable(&store).1.revert_epoch,
            before.1.revert_epoch + 1,
            "{id}"
        );
        assert_eq!(transcript(), None, "{id}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_synthetic_declared_head_does_not_take_its_new_neighbor_out() {
    for (id, named, submitted, expected) in [
        (
            "synthetic-older-head",
            F1,
            &["m2", "n", "m3", "m4", "m5"][..],
            &["n", "m3", "m4", "m5"][..],
        ),
        (
            "synthetic-rendered-head",
            F2,
            &["m4", "n", "m5", "m6"][..],
            &["n", "m5", "m6"][..],
        ),
    ] {
        let (handler, store, _dir) = holding_as(id, Held::InUse).await;
        assert!(!identity_mids(&store).iter().any(|mid| mid == "n"));
        let mut request = body(submitted, declared(named));
        request["messages"][0]["ck"]["meta"]["synthetic"] = json!(true);
        // Also exercise the HARD check of the minted, now synthetic end.
        request["render_config"] = json!("cfg-synthetic-head");
        let resolved = resolution(&store, &request);
        assert_eq!(
            resolved.ordinals[1],
            if named == F1 { 3 } else { 5 },
            "{id}"
        );
        let answer = call(&handler, request).await;
        assert_eq!(answer["status"], "ok", "{id}: {answer}");
        assert_eq!(answer["boundary"], declared(named), "{id}: {answer}");
        assert_eq!(served_mids(&answer), expected, "{id}: {answer}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_deferred_revert_names_only_the_boundary_that_still_stands() {
    for (id, survivor, restored) in [
        ("deferred-survivor", F1, false),
        ("deferred-null", None, false),
        ("deferred-restored", F1, true),
    ] {
        let (handler, store, dir) = holding_as(id, Held::InUse).await;
        let host = if survivor.is_some() {
            &["m2", "x", "m3", "m4", "m5"][..]
        } else {
            &["x", "m1", "m2", "m3", "m4", "m5"][..]
        };
        let mut switched = body(host, declared(survivor));
        for (field, value) in [
            ("lineage_switched", json!(true)),
            ("descent_edge_id", json!(1)),
            ("prior_conversation_key", json!("prior")),
            ("prior_epoch", json!(1)),
            ("new_epoch", json!(2)),
            ("constituents", json!([["prior", id, 2]])),
        ] {
            switched[field] = value;
        }
        let before = durable(&store);
        let pending = call(&handler, switched.clone()).await;
        assert_eq!(pending["boundary"], declared(survivor), "{id}: {pending}");
        assert_eq!(
            pending["reconcile_pending"],
            survivor.is_some(),
            "{id}: {pending}"
        );
        assert_eq!(
            durable(&store).1.history_summarizer.state,
            memory_store::HistorySummarizerPhase::Idle
        );
        assert!(
            served_mids(&pending).iter().any(|mid| mid == "x"),
            "{id}: {pending}"
        );
        assert_eq!(durable(&store).2, before.2);
        assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch);

        // No word is recorded that an answer which named the fold above the cut was applied, though that fold was in
        // use ahead of it.
        let (mid, sequence) = F2.unwrap();
        let word = store.confirm_applied_boundary(session(), mid, sequence, None);
        assert_eq!(word.unwrap(), Some(false), "{id}");

        // A consumer that lost the response can only rediscover the same safe prefix, even
        // after a restart. A cached declaration above it must not clear the pending proof.
        drop(handler);
        drop(store);
        let (handler, store) = reopened(&dir).await;
        let page = crate::window_coverage::boundary_page(&store, session(), None).unwrap();
        let expected_page: Vec<Value> = survivor
            .iter()
            .map(|&(mid, seq)| anchor(mid, seq))
            .collect();
        assert_eq!(page["anchors"], json!(expected_page), "{id}: {page}");
        let after_restart = durable(&store);
        let stale = call(&handler, body(&["m4", "m5"], declared(F2))).await;
        assert_eq!(stale["status"], "boundary_unknown", "{id}: {stale}");
        assert_eq!(durable(&store), after_restart);

        let again = call(&handler, switched).await;
        assert_eq!(again["boundary"], declared(survivor), "{id}: {again}");
        assert_eq!(
            again["reconcile_pending"],
            survivor.is_some(),
            "{id}: {again}"
        );
        assert_eq!(durable(&store).2, before.2);
        assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch);

        let next_host = if restored {
            &["m2", "m3", "m4", "m5"][..]
        } else {
            host
        };
        let next = call(&handler, body(next_host, again["boundary"].clone())).await;
        assert_eq!(next["status"], "ok", "{id}: {next}");
        assert!(durable(&store).1.deferred_coverage_cut.is_none(), "{id}");
        if restored {
            assert_eq!(next["boundary"], declared(F2), "{next}");
            assert_eq!(durable(&store).2, before.2);
            assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch);
        } else {
            assert_eq!(next["boundary"], declared(survivor), "{id}: {next}");
            assert!(
                served_mids(&next).iter().any(|mid| mid == "x"),
                "{id}: {next}"
            );
            assert_eq!(durable(&store).2.len(), usize::from(survivor.is_some()));
            assert_eq!(durable(&store).1.revert_epoch, before.1.revert_epoch + 1);
        }
    }
}

/// What a cell got wrong.
#[derive(Default)]
struct Faults(Vec<String>);

impl Faults {
    fn same<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, found: T, wanted: T) {
        if found != wanted {
            self.0
                .push(format!("{what} is {found:?} and not {wanted:?}"));
        }
    }

    /// Looks at the answer to a window that starts at `from` and goes on to `end`, and at what is stored behind
    /// it. A removal moves the epoch once, and nothing else does.
    fn look(
        &mut self,
        when: &str,
        answer: &Value,
        (array, from, end): (&[&str], usize, usize),
        cell: &Cell,
        (store, epoch): (&MemoryStore, u64),
    ) {
        self.same(&format!("{when}, status"), &answer["status"], &json!("ok"));
        if answer["status"] != "ok" {
            self.0.push(format!("{when}, the answer: {answer}"));
            return;
        }
        let boundary = declared(cell.names);
        self.same(&format!("{when}, boundary"), &answer["boundary"], &boundary);
        let pending = &answer["reconcile_pending"];
        self.same(&format!("{when}, pending"), pending, &json!(false));
        let mids = served_mids(answer);
        let mids: Vec<&str> = mids.iter().map(String::as_str).collect();
        let served = cell.served(&array[from..end]);
        self.same(&format!("{when}, served"), &mids, &served);

        let text = answer["messages"].to_string();
        let told: Vec<i64> = (1..=3)
            .filter(|sequence| text.contains(&format!("summary {sequence}")))
            .collect();
        let mut wanted = cell.summaries();
        wanted.reverse();
        self.same(&format!("{when}, told summaries"), &told, &wanted);
        let is_read = |mid: &str| {
            told.iter()
                .any(|sequence| read_by(*sequence).contains(&mid))
        };
        let lost: Vec<&str> = array[..end]
            .iter()
            .copied()
            .filter(|mid| !mids.contains(mid) && !is_read(mid) && !is_synthetic(mid))
            .collect();
        self.same(&format!("{when}, lost"), lost, Vec::new());

        let folds = store.load_history_segments(session()).unwrap();
        let kept: Vec<i64> = folds.iter().map(|fold| fold.sequence).collect();
        self.same(&format!("{when}, stored folds"), &kept[..], cell.kept);
        let loaded = store.load(session()).unwrap();
        self.same(&format!("{when}, epoch"), loaded.meta.revert_epoch, epoch);
        let pending = loaded.core.reconcile_pending;
        self.same(&format!("{when}, stored pending"), pending, false);
        if let Some((_, sequence)) = cell.names {
            // The last number of a fold is twice its sequence here.
            let covered = Some(2 * u64::try_from(sequence).unwrap());
            let found = loaded.meta.coverage_ordinal;
            self.same(&format!("{when}, covered number"), found, covered);
        }
    }
}

/// Looks at the page that a walk gets: no fold that the window has disproved, and as in use none that no request has
/// declared.
async fn look_at_walk(faults: &mut Faults, handler: &Handler, (state, cell): (Held, &Cell)) {
    let request = json!({ "method": "transform.boundary", "session_id": session() });
    let PreparedOutcome::Response(bytes) = handler.dispatch_value(test_route(7), request).await
    else {
        panic!("discovery answers a page");
    };
    let page: Value = serde_json::from_slice(&bytes).unwrap();
    let anchors: Vec<Value> = cell
        .listed(state)
        .into_iter()
        .map(|(sequence, is_in_use)| {
            let mut listed = anchor(read_by(sequence)[1], sequence);
            if !is_in_use {
                listed["in_use"] = json!(false);
            }
            listed
        })
        .collect();
    faults.same("walk, anchors", &page["anchors"], &json!(anchors));
}

async fn faults_of(state: Held, cell: &Cell) -> Faults {
    let mut faults = Faults::default();
    let (handler, store, _dir) = holding(state).await;
    let (mut array, range) = cell.parsed();
    let before = durable(&store);
    let stored: Vec<i64> = before.2.iter().map(|fold| fold.sequence).collect();
    let epoch = before.1.revert_epoch + u64::from(stored != cell.kept);

    let (mut from, mut end) = (range.start, range.end);
    let follows = end < array.len();
    let first = window(&array[range], &declared(cell.declares), follows);
    let mut answer = call(&handler, first).await;
    let is_asked = answer["status"] == "boundary_unknown";
    faults.same("asked for more", is_asked, cell.is_asked);
    if is_asked {
        let is_unwritten = durable(&store) == before;
        faults.same("the question writes nothing", is_unwritten, true);
        // The consumer walks for another pair where it sent one, and sends null again where it did not. Both
        // windows go to the end of the array.
        let (at, boundary) = if cell.declares.is_some() {
            discovered(&handler, &array).await
        } else {
            (0, Value::Null)
        };
        (from, end) = (at, array.len());
        answer = call(&handler, window(&array[from..], &boundary, false)).await;
    }
    let sent = (&array[..], from, end);
    faults.look("answer", &answer, sent, cell, (&store, epoch));
    if answer["status"] != "ok" {
        return faults;
    }
    look_at_walk(&mut faults, &handler, (state, cell)).await;

    array.push("z1");
    let boundary = answer["boundary"].clone();
    let named = boundary["mid"].as_str();
    let at = named.map_or(Some(0), |named| array.iter().position(|mid| *mid == named));
    let Some(at) = at else {
        faults.0.push(format!(
            "the answer names {boundary}, whose message is gone"
        ));
        return faults;
    };
    let next = call(&handler, window(&array[at..], &boundary, false)).await;
    let sent = (&array[..], at, array.len());
    faults.look("next", &next, sent, cell, (&store, epoch));
    faults
}

async fn check(state: Held, cells: &[Cell]) {
    let mut wrong = Vec::new();
    for cell in cells {
        wrong.extend(cell.told(faults_of(state, cell).await));
    }
    assert!(
        wrong.is_empty(),
        "{state:?}: {} of {} cells\n{}",
        wrong.len(),
        cells.len(),
        wrong.join("\n")
    );
}

#[tokio::test(flavor = "current_thread")]
async fn nothing_is_stored() {
    let cells = [
        cell("E1", "[m1 m2 m3]", None, None, &[]),
        cell("E1+", "[m1 m2] m3", None, None, &[]),
        cell("E3", "m1 m2 m3 [m4 m5]", F2, None, &[]).asked(),
    ];
    check(Held::Nothing, &cells).await;
}

#[tokio::test(flavor = "current_thread")]
async fn no_stored_fold_is_in_use() {
    let cells = [
        cell("P1", "[m1 m2 m3 m4 m5 m6]", None, F2, &[1, 2]),
        cell("P1+", "[m1 m2 m3 m4 m5] m6", None, F2, &[1, 2]),
        cell("P2 one left", "[m1 m2 m4 m5 m6]", None, F1, &[1]),
        cell("P2+ one left", "[m1 m2 m4 m5] m6", None, F1, &[1]),
        cell("P2 one came", "[m1 m2 m3 n m4 m5]", None, F1, &[1]),
        cell("P2+ one came", "[m1 m2 m3 n m4] m5", None, F1, &[1]),
        cell("P3 one came ahead", "[n m1 m2 m3 m4]", None, None, &[]),
        cell("P3+ one came ahead", "[n m1 m2 m3] m4", None, None, &[]),
        cell("P3 two left ahead", "[m3 m4 m5 m6]", None, None, &[]),
        cell("P4 to P1", "[m1 m2 m3] m4 m5", None, F2, &[1, 2]).asked(),
        cell("P4 to P2", "[m1 m2 m3] x4 x5", None, F1, &[1]).asked(),
        cell("P4 to P3", "[m1] x2 x3", None, None, &[]).asked(),
        cell("P5 older", "m1 [m2 m3 m4 m5]", F1, F2, &[1, 2]).asked(),
        cell("P5 newest", "m1 m2 m3 [m4 m5 m6]", F2, F2, &[1, 2]).asked(),
    ];
    check(Held::Stored, &cells).await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_newest_fold_is_in_use() {
    let no_such_fold = Some(("m4", 9));
    let of_another_message = Some(("m6", 2));
    let cells = [
        cell("U1", "m1 m2 m3 [m4 m5 m6]", F2, F2, &[1, 2]),
        cell("U1+", "m1 m2 m3 [m4 m5] m6", F2, F2, &[1, 2]),
        cell("U2a", "m1 [m2 m3 m4 m5]", F1, F2, &[1, 2]),
        cell("U2a+", "m1 [m2 m3 m4 m5] m6", F1, F2, &[1, 2]),
        cell("U2a one left", "m1 [m2 m4 m5]", F1, F2, &[1, 2]),
        cell("U2a+ one left", "m1 [m2 m4 m5] m6", F1, F2, &[1, 2]),
        cell("U2b", "m1 [m2 m3 n m4 m5]", F1, F1, &[1]),
        cell("U2b+", "m1 [m2 m3 n m4] m5", F1, F1, &[1]),
        cell("U2b+ m4 behind", "m1 [m2 n] m3 m4 m5", F1, F1, &[1]),
        cell("U2c", "m1 [m2 x3 x4]", F1, F1, &[1]),
        cell("U2c+", "m1 [m2 x3 x4] x5", F1, F1, &[1]),
        cell("U2d to U1", "m1 [m2 m3] m4 m5", F1, F2, &[1, 2]).asked(),
        cell("U2d to U2c", "m1 [m2 m3] x4 x5", F1, F1, &[1]).asked(),
        cell("U2f", "m1 [m2 m3 m5 m4 m6]", F1, F1, &[1]),
        cell("U3 a", "m1 m2 m3 [m4 m5 m6]", no_such_fold, F2, &[1, 2]).asked(),
        cell(
            "U3 b",
            "m1 m2 m3 m4 m5 [m6]",
            of_another_message,
            F2,
            &[1, 2],
        )
        .asked(),
        cell("U4a", "[m1 m2 m3 m4 m5]", None, F2, &[1, 2]),
        cell("U4a+", "[m1 m2 m3 m4 m5] m6", None, F2, &[1, 2]),
        cell("U4b without m3", "[m1 m2 m4 m5 m6]", None, F1, &[1]),
        // The number of `m4` lies behind the window, and `m4` is shown under another.
        cell("U4b+ without m3", "[m1 m2 m4] m5", None, F1, &[1]),
        cell("U4b without m1", "[m2 m3 m4 m5 m6]", None, None, &[]),
        cell("U4c", "[m1 m2 m3 m5 m6 m4 m7]", None, F1, &[1]),
        cell("U4d", "[m1 m6 m4 m5 m7]", None, None, &[]),
        cell("U5a", "[m1 m2 m3 n m4 m5]", None, F1, &[1]),
        cell("U5a+", "[m1 m2 m3 n m4] m5", None, F1, &[1]),
        cell("U5a+ m4 behind", "[m1 m2 n] m3 m4 m5", None, F1, &[1]),
        cell("U5b", "[m1 m2 x3 x4]", None, F1, &[1]),
        cell("U5b+", "[m1 m2 x3 x4] x5", None, F1, &[1]),
        cell("U5c to U4a", "[m1 m2 m3] m4 m5", None, F2, &[1, 2]).asked(),
        cell("U5c to U5a", "[m1 m2 m3] n m4 m5", None, F1, &[1]).asked(),
        cell("U5c to U5b", "[m1 m2 m3] x4 x5", None, F1, &[1]).asked(),
        cell("U5c to U6", "[m1] x2 x3", None, None, &[]).asked(),
        // A synthetic message shows no number, so nothing is said of the fourth.
        cell("U5d", "[m1 m2 m3 y1] m4 m5", None, F2, &[1, 2]).asked(),
        cell("U6 all new", "[x1 x2 x3]", None, None, &[]),
        cell("U6+ all new", "[x1 x2] x3", None, None, &[]),
        cell("U6 one ahead", "[n m1 m2 m3 m4 m5]", None, None, &[]),
        cell("U7 behind F1", "[m1 m2 s1 m3 m4 m5]", None, F1, &[1]),
        cell("U7 ahead of all", "[s1 m3 m4 m5 m6]", None, None, &[]),
    ];
    check(Held::InUse, &cells).await;
}

/// A window can disprove the newest fold alone, or two at once.
#[tokio::test(flavor = "current_thread")]
async fn a_third_fold_is_in_use() {
    let cells = [
        cell("U1", "m1 m2 m3 m4 m5 [m6 m7 m8]", F3, F3, &[1, 2, 3]),
        cell("U2a", "m1 [m2 m3 m4 m5 m6 m7]", F1, F3, &[1, 2, 3]),
        cell("U2e", "m1 [m2 m3 m4 n m5 m6 m7]", F1, F2, &[1, 2]),
        cell("U2e+", "m1 [m2 m3 m4 n m5] m6 m7", F1, F2, &[1, 2]),
        cell("U2b", "m1 [m2 m3 n m4 m5 m6]", F1, F1, &[1]),
        cell("U5a", "[m1 m2 m3 m4 n m5 m6 m7]", None, F2, &[1, 2]),
        cell("U5a two go", "[m1 m2 m3 n m4 m5 m6]", None, F1, &[1]),
        cell("U5b", "[m1 m2 m3 m4 x5 x6]", None, F2, &[1, 2]),
        cell("U6", "[n m1 m2 m3 m4 m5 m6]", None, None, &[]),
    ];
    check(Held::LaterInUse, &cells).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_later_fold_is_stored() {
    let cells = [
        cell("L1", "m1 m2 m3 [m4 m5 m6 m7 m8]", F2, F2, &[1, 2, 3]),
        cell("L1 null", "[m1 m2 m3 m4 m5 m6 m7]", None, F2, &[1, 2, 3]),
        // What is stored is due where a suffix follows.
        cell("L1+", "m1 m2 m3 [m4 m5 m6 m7] m8", F2, F3, &[1, 2, 3]),
        cell("L2 one came", "m1 m2 m3 [m4 m5 n m6 m7]", F2, F2, &[1, 2]),
        cell("L2+ one came", "m1 m2 m3 [m4 m5 n m6] m7", F2, F2, &[1, 2]),
        cell("L2 one left", "m1 m2 m3 [m4 m6 m7]", F2, F2, &[1, 2]),
        cell("L2+ one left", "m1 m2 m3 [m4 m6 m7] m8", F2, F2, &[1, 2]),
        // `m5` and `m6` can stand behind the window, and each has another number there than the fold gives it.
        cell("L2+ m5 behind", "m1 m2 m3 [m4 n] m5 m6 m7", F2, F2, &[1, 2]),
        cell("L2 undone", "m1 m2 m3 [m4 m5 x6 x7]", F2, F2, &[1, 2]),
        cell("L3", "m1 m2 m3 [m4 m5]", F2, F2, &[1, 2]),
        cell("L4 to L1", "m1 m2 m3 [m4 m5] m6 m7", F2, F2, &[1, 2, 3]).asked(),
        cell("L4 to L2", "m1 m2 m3 [m4 m5] x6 x7", F2, F2, &[1, 2]).asked(),
        cell("L4 to L3", "m1 m2 m3 [m4] m5", F2, F2, &[1, 2]).asked(),
        cell("L5", "m1 [m2 m3 n m4] m5 m6 m7", F1, F1, &[1]),
        cell("L5 null", "[m1 m2 x3 x4] x5 x6", None, F1, &[1]),
        cell("U2a", "m1 [m2 m3 m4 m5 m6 m7]", F1, F2, &[1, 2, 3]),
        // The pair gives the number again from the fold that it finds, so `m6` is the sixth.
        cell("U2g", "m1 [m2 m4 m5 m6 m7]", F1, F2, &[1, 2, 3]),
        cell("U2b", "m1 [m2 m3 n m4 m5 m6 m7]", F1, F1, &[1]),
        cell("U3 c", "m1 m2 m3 m4 m5 [m6 m7]", F3, F2, &[1, 2, 3]).asked(),
        cell("U5b", "[m1 m2 x3 m6 m7]", None, F1, &[1]),
        cell("U6", "[x1 x2 m6 m7]", None, None, &[]),
    ];
    check(Held::Later, &cells).await;
}

/// `m5` stands between the two folds under a number that neither covers.
#[tokio::test(flavor = "current_thread")]
async fn a_later_fold_leaves_a_message_out() {
    let cells = [cell("L2", "m1 m2 m3 [m4 m5 m6 m7]", F2, F2, &[1, 2])];
    check(Held::LaterWithGap, &cells).await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_fold_in_use_is_removed_and_its_pass_is_lost() {
    let cells = [
        cell("X1 one came", "m1 [m2 m3 n m4 m5]", F1, F1, &[1]),
        cell("X1+ one came", "m1 [m2 m3 n m4] m5", F1, F1, &[1]),
        cell("X1 as it was", "m1 [m2 m3 m4 m5 m6]", F1, F1, &[1]),
        cell("X1 m4 is gone", "m1 [m2 x3 x4]", F1, F1, &[1]),
        cell("X1 null, one came", "[m1 m2 m3 n m4 m5]", None, F1, &[1]),
        cell("X1+ null, one came", "[m1 m2 m3 n m4] m5", None, F1, &[1]),
        cell("X1 null, as it was", "[m1 m2 m3 m4 m5 m6]", None, F1, &[1]),
        cell("X1 null, m4 is gone", "[m1 m2 x3 x4]", None, F1, &[1]),
        cell("X3", "m1 m2 m3 [m4 m5 m6]", F2, F1, &[1]).asked(),
        cell("X6", "[x1 x2 x3]", None, None, &[]),
    ];
    check(Held::Interrupted, &cells).await;
}

/// Starts a run that reads `m5` and `m6`, and gives what it publishes with.
fn begin_run(
    handler: &Handler,
    store: &MemoryStore,
) -> memory_store::HistorySummarizerPublishPredicate {
    let loaded = store.load(session()).unwrap();
    let stored = store.all_block_identities_for_test(session());
    let selected: Vec<_> = ["m5", "m6"]
        .iter()
        .map(
            |mid| memory_store::HistorySummarizerSelectedMessageIdentity {
                mid: mid.to_string(),
                block_identities: stored[*mid].clone(),
            },
        )
        .collect();
    let run = memory_store::HistorySummarizerPublishPredicate {
        firing_seq: 1,
        producer_run_id: "fold-cells-run".to_string(),
        chunk_fingerprint: "fold-cells-chunk".to_string(),
        selected_range_identities: selected.clone(),
        history_segment_set_generation: memory_store::HistorySegmentSetGeneration::new(2),
    };
    let mut meta = loaded.meta.clone();
    meta.history_summarizer = HistorySummarizerDurableState {
        state: memory_store::HistorySummarizerPhase::AwaitingProducer,
        firing_seq: run.firing_seq,
        chunk_range: Some(HistorySummarizerChunkRange {
            from_ordinal: 5,
            to_ordinal: 6,
        }),
        chunk_fingerprint: run.chunk_fingerprint.clone(),
        selected_range_identities: selected,
        producer_session_id: Some("fold-cells-producer".to_string()),
        producer_run_id: Some(run.producer_run_id.clone()),
        fired_at_ms: Some(1),
        expected_revert_epoch: loaded.meta.revert_epoch,
        history_segment_set_generation: run.history_segment_set_generation,
        ..Default::default()
    };
    store
        .commit(session(), loaded.row_version, &loaded.core, &meta)
        .unwrap();
    // A daemon that has no such run asks its producer for it. This one is asked already.
    let token = tokio_util::sync::CancellationToken::new();
    let mut asked = handler.reattaching_sessions.lock().unwrap();
    asked.insert(session().to_string(), token);
    run
}

fn publish(
    store: &MemoryStore,
    run: &memory_store::HistorySummarizerPublishPredicate,
    expected_revert_epoch: u64,
) -> Result<(), String> {
    store
        .publish_history_summarizer_chunk(memory_store::HistorySummarizerPublishRequest {
            session_id: session(),
            expected_row_version: store.load(session()).unwrap().row_version,
            expected_revert_epoch,
            predicate: run,
            project_path: "git:fold-cells",
            history_segments: &[segment(3, 5, 6)],
            events: &[],
            primer_candidates: &[],
            user_memory_candidates: &[],
            publication_floor_ordinal: 7,
            memory_reviewer_nonadmission: None,
            memory_reviewer_activation: None,
            published_at_ms: 1,
        })
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// A run reads `m5` and `m6` while the request comes in, and publishes behind it.
async fn faults_of_run(cell: &Cell, is_taken: bool) -> Faults {
    let mut faults = Faults::default();
    let (handler, store, _dir) = holding(Held::InUse).await;
    let begun = store.load(session()).unwrap().meta.revert_epoch;
    let run = begin_run(&handler, &store);
    let (array, range) = cell.parsed();
    let sent = (&array[..], range.start, range.end);
    let follows = range.end < array.len();
    let request = window(&array[range], &declared(cell.declares), follows);
    let answer = call(&handler, request).await;
    let epoch = begun + u64::from(cell.names != F2);
    faults.look("answer", &answer, sent, cell, (&store, epoch));
    let published = publish(&store, &run, begun);
    if published.is_ok() != is_taken {
        faults.0.push(format!("the summary: {published:?}"));
    }
    faults
}

/// The summary is refused where the fold ahead of it goes, where a message that it read is gone, and where one
/// that it did not read stands between two that it did.
#[tokio::test(flavor = "current_thread")]
async fn a_run_is_under_way() {
    let taken = [
        cell("as it was", "m1 m2 m3 [m4 m5 m6 m7]", F2, F2, &[1, 2]),
        // `m6` can stand behind the window, and so can both.
        cell("m6 behind", "m1 m2 m3 [m4 m5] m6 m7", F2, F2, &[1, 2]),
        cell("both behind", "m1 m2 m3 [m4] m5 m6", F2, F2, &[1, 2]),
    ];
    let refused = [
        cell("the fold goes", "m1 [m2 m3 n m4 m5 m6]", F1, F1, &[1]),
        cell("m5 is gone", "m1 m2 m3 [m4 m6 m7]", F2, F2, &[1, 2]),
        cell("m6 is gone", "m1 m2 m3 [m4 m5 m7]", F2, F2, &[1, 2]),
        cell("m5 is gone+", "m1 m2 m3 [m4 m6] m7", F2, F2, &[1, 2]),
        cell("both are gone+", "m1 m2 m3 [m4 x5 x6] x7", F2, F2, &[1, 2]),
        cell("one came", "m1 m2 m3 [m4 m5 n m6 m7]", F2, F2, &[1, 2]),
        cell("one came+", "m1 m2 m3 [m4 m5 n m6] m7", F2, F2, &[1, 2]),
        // Another message of the session, which the run does not read.
        cell("m2 came", "m1 m3 [m4 m5 m2 m6 m7]", F2, F2, &[1, 2]),
        cell(
            "one came, m6 behind",
            "m1 m2 m3 [m4 m5 n] m6",
            F2,
            F2,
            &[1, 2],
        ),
    ];
    let mut wrong = Vec::new();
    for (cells, is_taken) in [(&taken[..], true), (&refused[..], false)] {
        for cell in cells {
            wrong.extend(cell.told(faults_of_run(cell, is_taken).await));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// A message that the run reads is synthetic now and has no number, and another message has the one that it
/// had. No fold goes, so the epoch alone would let the summary in.
#[tokio::test(flavor = "current_thread")]
async fn a_run_is_refused_where_a_message_of_it_turned_synthetic() {
    let (handler, store, _dir) = holding(Held::InUse).await;
    let begun = store.load(session()).unwrap().meta.revert_epoch;
    let run = begin_run(&handler, &store);
    let mut request = window(&["m4", "m5", "m6", "x"], &declared(F2), false);
    request["messages"][2]["ck"]["meta"]["synthetic"] = json!(true);
    let answer = call(&handler, request).await;
    assert_eq!(answer["status"], "ok", "{answer}");
    assert_eq!(store.load(session()).unwrap().meta.revert_epoch, begun);
    let refused = publish(&store, &run, begun).unwrap_err();
    assert!(refused.contains("m6"), "{refused}");
}

/// The pass that removes the fold in use meets a conflict ahead of its own commit, or dies there and the
/// store is opened again. The end of the removed fold still stands in the window each time.
#[tokio::test(flavor = "current_thread")]
async fn a_removal_whose_pass_is_interrupted_loses_no_message() {
    for (id, dies, walks) in [
        ("fold-cells-conflict", false, false),
        ("fold-cells-panic", true, false),
        ("fold-cells-panic-walk", true, true),
    ] {
        let (handler, store, dir) = holding_as(id, Held::InUse).await;
        let array = ["m1", "m2", "m3", "n", "m4", "m5"];
        let epoch = store.load(session()).unwrap().meta.revert_epoch + 1;
        let at_interruption = Arc::new(Mutex::new(None));
        let (at_store, seen) = (Arc::clone(&store), Arc::clone(&at_interruption));
        // The hook is keyed by the session, and `session()` is not known on the thread of the pass.
        arm_steps(id, move |_| {
            if at_store.load_history_segments(id).unwrap().len() == 2 {
                return true;
            }
            let loaded = at_store.load(id).unwrap();
            let is_pending = loaded.core.reconcile_pending;
            *seen.lock().unwrap() = Some((loaded.meta.revert_epoch, is_pending));
            assert!(!dies, "the pass dies behind the removal");
            bump(&at_store, id);
            false
        });
        let mut answer = call(&handler, body(&array, Value::Null)).await;
        let found = *at_interruption.lock().unwrap();
        // One write takes the rows away, moves the epoch and leaves the flag.
        assert_eq!(found, Some((epoch, true)), "{id}: {answer}");
        let (mut handler, mut store) = (handler, store);
        let mut from = 0;
        if dies {
            assert_eq!(answer["code"], "internal_error", "{id}: {answer}");
            drop(handler);
            drop(store);
            (handler, store) = reopened(&dir).await;
            let mut boundary = Value::Null;
            if walks {
                (from, boundary) = discovered(&handler, &array).await;
                assert_eq!(boundary, declared(F1), "{id}");
            }
            answer = call(&handler, body(&array[from..], boundary)).await;
        }
        let mut faults = Faults::default();
        let wanted = cell(id, "[m1 m2 m3 n m4 m5]", None, F1, &[1]);
        let end = array.len();
        faults.same("action", &answer["action"], &json!("HARD"));
        faults.look(
            "answer",
            &answer,
            (&array, from, end),
            &wanted,
            (&store, epoch),
        );
        let next = call(&handler, body(&array[1..], declared(F1))).await;
        faults.look("next", &next, (&array, 1, end), &wanted, (&store, epoch));
        assert!(faults.0.is_empty(), "{id}:\n{}", faults.0.join("\n"));
    }
}
