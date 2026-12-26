use super::fold_authority_handler_tests::native_config;
use super::*;
use crate::transform::tests::comp;

const FOREIGN_TEXT: &str = "words that a newer build froze";

/// One road of a pass, with the row it needs of the session's state and the request that takes it.
struct Road {
    native: bool,
    boundary: &'static str,
    meta: Value,
    folds: Vec<StoredHistorySegment>,
    messages: Vec<IngressMessage>,
    body: Value,
    /// What the road leaves in the store for a session whose shape the build knows.
    taken: fn(&MemoryStore) -> bool,
}

impl Default for Road {
    fn default() -> Self {
        Self {
            native: false,
            boundary: "m1#0",
            meta: json!({}),
            folds: vec![comp(1, 1, 1, "m1", "the first turn")],
            messages: turns(&["m1", "m2", "m3"]),
            body: json!({}),
            taken: |store| load(store).row_version > Some(1),
        }
    }
}

fn load(store: &MemoryStore) -> memory_store::LoadedState {
    store.load("ses").unwrap()
}

fn turns(mids: &[&str]) -> Vec<IngressMessage> {
    let turn = |(at, mid): (usize, &&str)| ck(mid, at as u64 + 1, &format!("turn {mid}"));
    mids.iter().enumerate().map(turn).collect()
}

fn merged(mut base: Value, over: &Value) -> Value {
    let over = over.as_object().unwrap().clone();
    base.as_object_mut().unwrap().extend(over);
    base
}

/// The request of a consumer that went on from the conversation `prior`.
fn switched() -> Value {
    json!({
        "lineage_switched": true,
        "descent_edge_id": 101,
        "prior_conversation_key": "prior",
        "prior_epoch": 0,
        "new_epoch": 1,
        "constituents": [["prior", "ses", 1]],
        "compaction_observed": true,
    })
}

/// Writes the row of `session` as JSON text. A foreign one is the row of a newer build: its frozen set has a unit, and
/// its core and its metadata have a field, that this build does not know.
fn plant(store: &MemoryStore, session: &str, foreign: bool, boundary: &str, meta: &Value) {
    let unit = |key: &str, text: &str| json!({ "key": key, "kind": "synthesized-region", "frozen_payload": text, "durability_class": "lineage" });
    let mut core = json!({
        "version": 1,
        "boundary_id": boundary,
        "frozen_units": [unit("m0", "stored m0"), unit("m1", "stored m1")],
    });
    let mut stored =
        json!({ "initialized": true, "last_render_config": "cfg0", "newest_live_ordinal": 3 });
    if foreign {
        let units = core["frozen_units"].as_array_mut().unwrap();
        units.push(unit("of-a-newer-build", FOREIGN_TEXT));
        core["of_a_newer_build"] = json!([1]);
        stored["of_a_newer_build"] = json!({ "kept": true });
    }
    let row = [
        session,
        &core.to_string(),
        &merged(stored, meta).to_string(),
    ];
    store
        .with_fenced_conn_for_test(|tx| {
            tx.execute(
                "INSERT INTO cache_state (session_id, row_version, core_state, meta) VALUES (?1, 1, ?2, ?3)",
                row,
            )
        })
        .unwrap();
}

/// Each row of each table but `pass_trace`, where a refused pass writes.
fn stored_rows(store: &MemoryStore) -> Vec<(String, Vec<String>)> {
    store
        .with_conn_for_test(|conn| {
            let tables = conn
                .prepare(
                    "SELECT name FROM sqlite_master WHERE type = 'table' AND name != 'pass_trace'
                       AND name NOT GLOB '*scan*' ORDER BY name",
                )?
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let rows_of = |table: String| {
                let mut statement = conn.prepare(&format!("SELECT * FROM \"{table}\""))?;
                let columns = statement.column_count();
                let rows = statement
                    .query_map([], |row| {
                        let cells = (0..columns).map(|at| row.get::<_, rusqlite::types::Value>(at));
                        Ok(format!(
                            "{:?}",
                            cells.collect::<rusqlite::Result<Vec<_>>>()?
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok((table, rows))
            };
            tables.into_iter().map(rows_of).collect()
        })
        .unwrap()
}

/// A handler whose store holds the session as `road` needs it, with a side-channel item that is due, and the request.
fn on(road: &Road, foreign: bool) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, Value) {
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    if road.native {
        let mut bound = binding(project.to_str().unwrap(), "ses");
        bound.config = native_config();
        handler.bind_route(test_route(7), bound);
    }
    let covered = if road.boundary.is_empty() {
        json!({})
    } else {
        let newest = road.folds.last().unwrap();
        json!({
            "coverage_ordinal": newest.end_message,
            "coverage_history_segment_seq": newest.sequence,
            "folded_history_segment_seq": newest.sequence,
        })
    };
    let meta = merged(
        merged(json!({ "eidnara_folds": !road.native }), &covered),
        &road.meta,
    );
    plant(&store, "ses", foreign, road.boundary, &meta);
    store.replace_history_segments("ses", &road.folds).unwrap();
    let body = merged(request(road.messages.clone()), &road.body);
    (handler, store, dir, body)
}

/// Two passes of the request are refused by name and leave each stored row as it was.
async fn refuses(handler: &Handler, store: &MemoryStore, body: Value) {
    let before = stored_rows(store);
    let received = store
        .load_pass_trace("ses")
        .unwrap()
        .map_or(0, |trace| trace.receive_count);
    for pass in 1..=2 {
        let outcome = call_transform_outcome(handler, body.clone()).await;
        for (was, is) in before.iter().zip(stored_rows(store)) {
            assert_eq!(*was, is, "pass {pass}");
        }
        let (code, message) = error_frame(outcome);
        assert_eq!(code, "session_state_unsupported", "pass {pass}: {message}");
        let trace = store.load_pass_trace("ses").unwrap().unwrap();
        assert_eq!(
            (trace.receive_count, trace.reject_count),
            (received + pass, pass)
        );
        let told = trace.last_reject_error.unwrap();
        for text in [&message, &told] {
            assert!(
                !text.contains(FOREIGN_TEXT) && !text.contains("turn m"),
                "{text}"
            );
        }
        assert_eq!(unsupported_sessions(&handler.health().await), 1);
    }
}

fn owe_a_side_channel_item(store: &MemoryStore) {
    store
        .with_fenced_conn_for_test(|tx| {
            tx.execute(
                "INSERT INTO history_summarizer_side_channel_outbox
                   (session_id, firing_seq, kind, source_start, source_end, item_index, payload_json, created_at_ms)
                 VALUES ('ses', 1, 'event', 1, 1, 0, 'no JSON', 0)",
                [],
            )
        })
        .unwrap();
}

async fn is_refused(road: Road) {
    let (handler, store, _dir, body) = on(&road, true);
    owe_a_side_channel_item(&store);
    refuses(&handler, &store, body).await;
    let elsewhere = request(turns(&["m8", "m9"]));
    let (code, _) = error_frame(call_transform_outcome(&handler, elsewhere).await);
    assert_eq!(code, "session_state_unsupported");
    assert_eq!(unsupported_sessions(&handler.health().await), 1);
}

async fn is_taken(road: Road) {
    let (handler, store, _dir, body) = on(&road, false);
    owe_a_side_channel_item(&store);
    call_transform_request(&handler, body).await;
    assert!((road.taken)(&store), "{:?}", load(&store));
    let untried: i64 = store
        .with_conn_for_test(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM history_summarizer_side_channel_outbox WHERE attempt_count = 0",
                [],
                |row| row.get(0),
            )
        })
        .unwrap();
    assert_eq!(untried, 0, "the pass drains the session's side channels");
    assert_eq!(unsupported_sessions(&handler.health().await), 0);
}

macro_rules! roads {
    ($($name:ident: $road:expr;)*) => {$(
        mod $name {
            use super::*;

            #[tokio::test(flavor = "current_thread")]
            async fn is_refused_and_leaves_each_row() {
                is_refused($road).await;
            }

            #[tokio::test(flavor = "current_thread")]
            async fn is_taken_by_a_known_shape() {
                is_taken($road).await;
            }
        }
    )*};
}

fn last_recut(store: &MemoryStore) -> String {
    load(store).meta.last_recut.unwrap_or_default()
}

fn fold_sequences(store: &MemoryStore) -> Vec<i64> {
    let folds = store.load_history_segments("ses").unwrap();
    folds.iter().map(|fold| fold.sequence).collect()
}

roads! {
    a_folding_pass: Road::default();
    an_additive_only_pass: Road {
        native: true,
        boundary: "",
        folds: Vec::new(),
        ..Road::default()
    };
    a_subagents_pass: Road {
        body: json!({ "is_subagent": true }),
        ..Road::default()
    };
    a_change_of_fold_authority: Road {
        native: true,
        meta: json!({ "eidnara_folds": true }),
        taken: |store| {
            last_recut(store).starts_with("fold authority reset") && fold_sequences(store).is_empty()
        },
        ..Road::default()
    };
    a_window_with_no_surviving_segment: Road {
        messages: turns(&["m2", "m3"]),
        taken: |store| {
            last_recut(store).starts_with("native recomp reset") && fold_sequences(store).is_empty()
        },
        ..Road::default()
    };
    a_switch_whose_window_has_no_surviving_segment: Road {
        messages: turns(&["m2", "m3"]),
        body: switched(),
        taken: |store| load(store).meta.pending_rewrite.is_some(),
        ..Road::default()
    };
    a_recorded_switch: Road {
        body: switched(),
        taken: |store| load(store).meta.lineage_descent_edge_id == 101,
        ..Road::default()
    };
    a_moved_fold: Road {
        boundary: "",
        folds: vec![comp(1, 1, 1, "m1", "stands"), comp(2, 2, 2, "m3", "moved")],
        taken: |store| fold_sequences(store) == [1],
        ..Road::default()
    };
    a_revert: Road {
        boundary: "m2#0",
        folds: vec![comp(1, 1, 1, "m1", "stays"), comp(2, 2, 2, "m2", "is gone")],
        messages: turns(&["m1", "m3"]),
        taken: |store| load(store).core.reconcile_pending,
        ..Road::default()
    };
    a_failed_lineage_anchor: Road {
        meta: json!({ "descent_completed": true }),
        taken: |store| load(store).core.reconcile_pending,
        ..Road::default()
    };
}

/// A session with no fold of its own goes on from `prior`, whose row the descent fences and whose state it copies.
fn descending(session: bool, prior: bool) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, Value) {
    let road = Road {
        boundary: "",
        folds: Vec::new(),
        messages: vec![lineage_summary_user(), ck("m2", 2, "turn m2")],
        body: switched(),
        ..Road::default()
    };
    let (handler, store, dir, body) = on(&road, session);
    plant(
        &store,
        "prior",
        prior,
        "",
        &json!({ "eidnara_folds": true }),
    );
    (handler, store, dir, body)
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_is_refused_where_the_session_or_the_one_before_it_is_of_an_unknown_shape() {
    for (session, prior) in [(true, false), (false, true)] {
        let (handler, store, _dir, body) = descending(session, prior);
        refuses(&handler, &store, body).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_over_two_edges_is_refused_where_the_first_conversation_is_of_an_unknown_shape() {
    for foreign in [true, false] {
        let (handler, store, _dir, mut body) = descending(false, foreign);
        plant(
            &store,
            "between",
            false,
            "",
            &json!({ "eidnara_folds": true, "descent_completed": true }),
        );
        body["new_epoch"] = json!(2);
        body["constituents"] = json!([["prior", "between", 1], ["between", "ses", 2]]);
        if foreign {
            refuses(&handler, &store, body).await;
            continue;
        }
        let answer = call_transform_request(&handler, body).await;
        assert_eq!(
            answer["lineage_descent_disposition"], "descended",
            "{answer}"
        );
        assert_eq!(
            load(&store).meta.lineage_descent_source_key.as_deref(),
            Some("between")
        );
        assert_eq!(
            store.load("prior").unwrap().meta.revert_epoch,
            1,
            "the descent fences it"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_that_is_done_is_refused_once_the_session_has_an_unknown_shape() {
    let (handler, store, _dir, body) = descending(false, false);
    let answer = call_transform_request(&handler, body.clone()).await;
    assert_eq!(
        answer["lineage_descent_disposition"], "descended",
        "{answer}"
    );
    let loaded = load(&store);
    assert!(loaded.meta.descent_completed && loaded.meta.lineage_descent_materialized);
    // The descent's fold is owed again, so a pass of this session is forced to a hard one.
    let mut meta = loaded.meta;
    meta.lineage_descent_materialized = false;
    let mut core = loaded.core;
    core.frozen_units[0].key = "of-a-newer-build".to_owned();
    store
        .commit("ses", loaded.row_version, &core, &meta)
        .unwrap();
    refuses(&handler, &store, body).await;
}
