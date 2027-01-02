use super::fold_authority_handler_tests::native_config;
use super::transient_tests::{listed, listed_in_this_run};
use super::*;
use crate::transform::tests::comp;
use crate::transient::TransientTools;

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
/// its core and its metadata have a field, that this build does not know. One that is not initialized holds what a
/// subagent's session does.
fn plant(store: &MemoryStore, session: &str, foreign: bool, boundary: &str, meta: &Value) {
    let unit = |key: &str, text: &str| json!({ "key": key, "kind": "synthesized-region", "frozen_payload": text, "durability_class": "lineage" });
    let units = if meta["initialized"] == json!(false) {
        json!([unit("red:m1#0", "[dropped]")])
    } else {
        json!([unit("m0", "stored m0"), unit("m1", "stored m1")])
    };
    let mut core = json!({ "version": 1, "boundary_id": boundary, "frozen_units": units });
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

/// Each row of each table but `pass_trace`, where a refused pass writes, and the tables of the secret scan, where the
/// write of that trace is recorded.
fn stored_rows(store: &MemoryStore) -> Vec<(String, Vec<String>)> {
    let mut rows = rows_of_each_table(store);
    rows.retain(|(table, _)| table != "pass_trace" && !table.contains("scan"));
    rows
}

/// A handler whose store holds the session as `road` needs it, and the request that takes the road.
fn on(road: &Road, foreign: bool) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, Value) {
    on_a_route_that_lists(listed_in_this_run(), road, foreign)
}

/// A list that names a tool, and one that cannot be read, beside the empty one.
fn lists() -> [TransientTools; 3] {
    [listed(&[]), listed(&["vault"]), TransientTools::every()]
}

fn on_a_route_that_lists(
    tools: TransientTools,
    road: &Road,
    foreign: bool,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, Value) {
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let mut bound = binding(project.to_str().unwrap(), "ses");
    if road.native {
        bound.config = native_config();
    }
    bound.config.transient_tools = tools;
    handler.bind_route(test_route(7), bound);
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

/// The tables that do not hold what they held `before`.
fn changed(before: &[(String, Vec<String>)], store: &MemoryStore) -> Vec<(String, Vec<String>)> {
    let mut after = stored_rows(store);
    after.retain(|table| !before.contains(table));
    after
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
        assert_eq!(changed(&before, store), [], "pass {pass}");
        let (code, message) = error_frame(outcome);
        assert_eq!(code, "session_state_unsupported", "pass {pass}: {message}");
        let trace = store.load_pass_trace("ses").unwrap().unwrap();
        assert_eq!(
            (trace.receive_count, trace.reject_count),
            (received + pass, pass)
        );
        let told = trace.last_reject_error.unwrap();
        for text in [&message, &told] {
            let named = [FOREIGN_TEXT, "of-a-newer-build", "turn m"];
            assert!(named.iter().all(|name| !text.contains(name)), "{text}");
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
    // Another road of the same session: no segment survives in this window.
    let before = stored_rows(&store);
    let elsewhere = request(turns(&["m8", "m9"]));
    let (code, _) = error_frame(call_transform_outcome(&handler, elsewhere).await);
    assert_eq!(code, "session_state_unsupported");
    assert_eq!(changed(&before, &store), []);
    assert_eq!(unsupported_sessions(&handler.health().await), 1);
}

async fn is_taken(road: Road) {
    let (handler, store, _dir, body) = on(&road, false);
    owe_a_side_channel_item(&store);
    call_transform_request(&handler, body).await;
    assert!((road.taken)(&store), "{:?}", load(&store));
    let drained = store.due_side_channel_markers();
    assert_eq!(
        drained.len(),
        1,
        "the pass drains the session's side channels"
    );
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

fn changing_authority() -> Road {
    Road {
        native: true,
        meta: json!({ "eidnara_folds": true }),
        ..Road::default()
    }
}

roads! {
    a_folding_pass: Road::default();
    an_additive_only_pass: Road {
        native: true,
        boundary: "",
        folds: Vec::new(),
        taken: |store| {
            load(store).row_version > Some(1) && store.all_block_identities_for_test("ses").is_empty()
        },
        ..Road::default()
    };
    a_subagents_pass: Road {
        body: json!({ "is_subagent": true }),
        taken: |store| {
            last_recut(store).starts_with("native recomp reset") && fold_sequences(store).is_empty()
        },
        ..Road::default()
    };
    a_pass_of_a_subagents_own_session: Road {
        boundary: "",
        folds: Vec::new(),
        meta: json!({ "initialized": false }),
        body: json!({ "is_subagent": true }),
        taken: |store| {
            let loaded = load(store);
            loaded.row_version > Some(1) && loaded.core.frozen_units[0].key == "red:m1#0"
        },
        ..Road::default()
    };
    a_change_of_fold_authority: Road {
        taken: |store| {
            last_recut(store).starts_with("fold authority reset") && fold_sequences(store).is_empty()
        },
        ..changing_authority()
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
        taken: |store| fold_sequences(store) == [1] && load(store).core.boundary_id == "m1#0",
        ..Road::default()
    };
    a_failed_lineage_anchor: Road {
        meta: json!({ "descent_completed": true }),
        taken: |store| load(store).core.reconcile_pending,
        ..Road::default()
    };
}

/// A session with no fold of its own whose request goes on from the conversation `prior`.
fn descending(foreign: bool) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, Value) {
    descending_on_a_route_that_lists(listed_in_this_run(), foreign)
}

fn descending_on_a_route_that_lists(
    tools: TransientTools,
    foreign: bool,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, Value) {
    let road = Road {
        boundary: "",
        folds: vec![comp(1, 1, 1, "s1", "history of ses")],
        messages: vec![lineage_summary_user(), ck("m2", 2, "turn m2")],
        body: switched(),
        ..Road::default()
    };
    on_a_route_that_lists(tools, &road, foreign)
}

fn plant_conversation(store: &MemoryStore, session: &str, foreign: bool, meta: Value) {
    let meta = merged(json!({ "eidnara_folds": true }), &meta);
    plant(store, session, foreign, "", &meta);
    let history = comp(1, 1, 2, "p2", &format!("history of {session}"));
    store.replace_history_segments(session, &[history]).unwrap();
}

fn histories(store: &MemoryStore) -> Vec<String> {
    let folds = store.load_history_segments("ses").unwrap();
    folds.into_iter().map(|fold| fold.content).collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_onto_a_session_of_an_unknown_shape_is_refused() {
    let (handler, store, _dir, body) = descending(true);
    plant_conversation(&store, "prior", false, json!({}));
    refuses(&handler, &store, body).await;
}

fn plant_between(store: &MemoryStore, foreign: bool, body: &mut Value) {
    plant_conversation(
        store,
        "between",
        foreign,
        json!({ "descent_completed": true }),
    );
    body["new_epoch"] = json!(2);
    body["constituents"] = json!([["prior", "between", 1], ["between", "ses", 2]]);
}

/// A column of a stored row, a text in it, and what a build that this one does not know has there.
type Damage = (&'static str, &'static str, &'static str);

const FOREIGN_UNIT: Damage = ("core_state", r#""key":"m1""#, r#""key":"of-a-newer-build""#);
const KEYLESS_UNIT: Damage = ("core_state", r#""key":"m1""#, r#""name":"m1""#);
const POSITIONAL_UNIT: Damage = (
    "core_state",
    r#""frozen_units":["#,
    r#""frozen_units":[["cav:x","terse_text_compression","p","lineage","1"],"#,
);
const NO_DAMAGE: Damage = ("core_state", r#""m1""#, r#""m1""#);
const UNDECODABLE: Damage = ("core_state", r#""lineage""#, r#""of-a-newer-build""#);
const UNDECODABLE_META: Damage = (
    "meta",
    r#""last_render_config":"cfg0""#,
    r#""last_render_config":7"#,
);
const NO_JSON: Damage = ("core_state", r#""boundary_id":"#, r#""boundary_id""#);
const NO_JSON_META: Damage = ("meta", r#""initialized":"#, r#""initialized""#);
const NO_ORDINAL: Damage = (
    "meta",
    r#""newest_live_ordinal":3"#,
    r#""newest_live_ordinal":0"#,
);

fn damage(store: &MemoryStore, session: &str, (column, known, foreign): (&str, &str, &str)) {
    let changed = store
        .with_fenced_conn_for_test(|tx| {
            tx.execute(
                &format!(
                    "UPDATE cache_state SET {column} = replace({column}, ?1, ?2)
                      WHERE session_id = ?3 AND instr({column}, ?1)"
                ),
                [known, foreign, session],
            )
        })
        .unwrap();
    assert_eq!(changed, 1);
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_from_a_conversation_of_an_unknown_shape_is_left_for_a_build_that_knows_it() {
    let cases: [&[(&str, Damage)]; 17] = [
        &[("prior", FOREIGN_UNIT)],
        &[("prior", KEYLESS_UNIT)],
        &[("prior", POSITIONAL_UNIT)],
        &[("prior", UNDECODABLE)],
        &[("prior", UNDECODABLE_META)],
        &[("prior", FOREIGN_UNIT), ("between", NO_DAMAGE)],
        &[("prior", UNDECODABLE), ("between", NO_DAMAGE)],
        &[("prior", UNDECODABLE_META), ("between", NO_DAMAGE)],
        &[("prior", NO_DAMAGE), ("between", FOREIGN_UNIT)],
        &[("prior", NO_DAMAGE), ("between", KEYLESS_UNIT)],
        &[("prior", NO_DAMAGE), ("between", UNDECODABLE_META)],
        &[("prior", NO_JSON)],
        &[("prior", NO_JSON), ("between", NO_DAMAGE)],
        &[("prior", NO_JSON_META)],
        &[("prior", NO_DAMAGE), ("between", NO_ORDINAL)],
        &[("prior", UNDECODABLE_META), ("between", FOREIGN_UNIT)],
        &[("prior", UNDECODABLE_META), ("between", NO_ORDINAL)],
    ];
    for (damages, tools) in cases
        .into_iter()
        .flat_map(|case| lists().map(|tools| (case, tools)))
    {
        let case = format!("{damages:?}, {tools:?}");
        let two_edges = damages.len() == 2;
        let (handler, store, _dir, mut body) = descending_on_a_route_that_lists(tools, false);
        plant_conversation(&store, "prior", false, json!({}));
        if two_edges {
            plant_between(&store, false, &mut body);
        }
        for (session, done) in damages {
            damage(&store, session, *done);
        }
        let others = || {
            let mut rows = stored_rows(&store);
            for (_, rows) in &mut rows {
                rows.retain(|row| {
                    !row.starts_with(r#"[Text("ses"), Integer("#) || row.contains("history of")
                });
            }
            rows
        };
        let before = others();
        let core = load(&store).core;
        let submitted = body["messages"].as_array().unwrap().clone();
        let submitted: Vec<_> = submitted.iter().map(|message| &message["ck"]).collect();
        for pass in 1..=2 {
            let answer = call_transform_request(&handler, body.clone()).await;
            assert_eq!(answer["action"], "PASSTHROUGH", "{case}: {answer}");
            assert_eq!(answer["messages"], json!(submitted), "{case}");
            assert!(
                answer.get("lineage_switch_consumed_id").is_none(),
                "{case}: {answer}"
            );
            assert_eq!(others(), before, "{case}");
            let ses = load(&store);
            assert_eq!(ses.core, core, "{case}");
            assert_eq!(
                ses.meta.lineage_descent_counters.pending_build_skew, pass,
                "{case}"
            );
        }
        assert_eq!(unsupported_sessions(&handler.health().await), 0, "{case}");

        for (session, (column, known, foreign)) in damages {
            damage(&store, session, (column, foreign, known));
        }
        let answer = call_transform_request(&handler, body).await;
        assert_eq!(
            answer["lineage_switch_consumed_id"], 101,
            "{case}: {answer}"
        );
        let source = if two_edges { "between" } else { "prior" };
        assert_eq!(
            histories(&store)[0],
            format!("history of {source}"),
            "{case}"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_is_left_pending_on_a_row_whose_text_is_no_utf_8() {
    for change in [
        "core_state = replace(core_state, 'stored m1', CAST(x'ff' AS TEXT))",
        "meta = replace(meta, 'cfg0', CAST(x'ff' AS TEXT))",
    ] {
        for (two_edges, tools) in [false, true]
            .into_iter()
            .flat_map(|edges| lists().map(|tools| (edges, tools)))
        {
            let (handler, store, _dir, mut body) = descending_on_a_route_that_lists(tools, false);
            plant_conversation(&store, "prior", false, json!({}));
            if two_edges {
                plant_between(&store, false, &mut body);
            }
            let sql = format!("UPDATE cache_state SET {change} WHERE session_id = 'prior'");
            store
                .with_fenced_conn_for_test(|tx| tx.execute(&sql, []))
                .unwrap();
            let answer = call_transform_request(&handler, body).await;
            assert_eq!(answer["action"], "PASSTHROUGH", "{change}: {answer}");
            let version = store
                .with_conn_for_test(|conn| {
                    let sql = "SELECT row_version FROM cache_state WHERE session_id = 'prior'";
                    conn.query_row(sql, [], |row| row.get::<_, i64>(0))
                })
                .unwrap();
            assert_eq!(version, 1, "{change}: nothing fences it");
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_from_conversations_of_a_known_shape_goes_on() {
    for (prior, between) in [
        (json!({}), false),
        (json!({ "initialized": false }), false),
        (json!({}), true),
    ] {
        let (handler, store, _dir, mut body) = descending(false);
        plant_conversation(&store, "prior", false, prior);
        if between {
            plant_between(&store, false, &mut body);
        }
        let answer = call_transform_request(&handler, body).await;
        assert_eq!(
            answer["lineage_descent_disposition"], "descended",
            "{answer}"
        );
        let source = if between { "between" } else { "prior" };
        let descended = load(&store).meta;
        assert_eq!(
            descended.lineage_descent_source_key.as_deref(),
            Some(source)
        );
        assert_eq!(histories(&store)[0], format!("history of {source}"));
        let fenced = store.load("prior").unwrap().meta;
        assert_eq!(fenced.revert_epoch, 1, "the descent fences it");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_switch_that_takes_nothing_from_a_conversation_of_an_unknown_shape_is_recorded() {
    let road = Road {
        body: switched(),
        ..Road::default()
    };
    let (handler, store, _dir, body) = on(&road, false);
    plant_conversation(&store, "prior", true, json!({}));
    let row_of_prior = || {
        let mut rows = stored_rows(&store);
        rows.retain(|(table, _)| table == "cache_state");
        let start = r#"[Text("prior")"#;
        rows.remove(0)
            .1
            .into_iter()
            .find(|row| row.starts_with(start))
    };
    let before = row_of_prior();
    let answer = call_transform_request(&handler, body).await;
    assert_eq!(
        answer["lineage_descent_disposition"], "already_bootstrapped",
        "{answer}"
    );
    assert_eq!(row_of_prior(), before);
}

#[tokio::test(flavor = "current_thread")]
async fn a_descent_whose_fold_is_owed_is_refused_once_the_session_has_an_unknown_shape() {
    let (handler, store, _dir, body) = descending(false);
    plant_conversation(&store, "prior", false, json!({}));
    call_transform_request(&handler, body.clone()).await;
    // Each call asserts first that the pass before it was the hard one that the descent owed.
    let owe_the_fold = |foreign: bool| {
        let mut loaded = load(&store);
        assert!(loaded.meta.lineage_descent_materialized);
        loaded.meta.lineage_descent_materialized = false;
        if foreign {
            loaded.core.frozen_units[0].key = "of-a-newer-build".to_owned();
        }
        store
            .commit("ses", loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
    };
    owe_the_fold(false);
    call_transform_request(&handler, body.clone()).await;
    owe_the_fold(true);
    refuses(&handler, &store, body).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_unit_that_is_told_by_no_known_key_is_of_an_unknown_shape() {
    let units = r#""frozen_units":["#;
    let queued = r#""pending_changes":[{"key":"of-a-newer-build","kind":"k","frozen_payload":"p","durability_class":"lineage"}],"frozen_units":["#;
    let queued_in_no_array = r#""pending_changes":{},"frozen_units":["#;
    let queued_as_null = r#""pending_changes":null,"frozen_units":["#;
    let initialized = r#""initialized":true"#;
    let renamed: Damage = ("core_state", r#""frozen_units":"#, r#""units":"#);
    let of_no_fold = json!({ "eidnara_folds": true, "initialized": false });
    let cases: [(Option<&Value>, &[Damage]); 13] = [
        (None, &[FOREIGN_UNIT]),
        (None, &[KEYLESS_UNIT]),
        (None, &[POSITIONAL_UNIT]),
        (None, &[("core_state", r#""key":"m1""#, r#""key":1"#)]),
        (None, &[("core_state", units, r#""frozen_units":["m0","#)]),
        (None, &[("core_state", units, queued)]),
        (None, &[("core_state", units, queued_in_no_array)]),
        (None, &[("core_state", units, queued_as_null)]),
        (None, &[renamed]),
        (Some(&of_no_fold), &[renamed]),
        (None, &[("meta", initialized, r#""once":true"#)]),
        (None, &[("meta", initialized, r#""initialized":1"#)]),
        (
            None,
            &[(
                "meta",
                initialized,
                r#""initialized":true,"bootstrap_seed_fold_pending":1"#,
            )],
        ),
    ];
    for ((meta, damages), tools) in cases
        .iter()
        .flat_map(|case| lists().map(|tools| (case, tools)))
    {
        let mut road = changing_authority();
        road.meta = meta.unwrap_or(&road.meta).clone();
        let (handler, store, _dir, body) = on_a_route_that_lists(tools, &road, false);
        for done in *damages {
            damage(&store, "ses", *done);
        }
        owe_a_side_channel_item(&store);
        refuses(&handler, &store, body).await;
    }
    let road = Road {
        meta: of_no_fold,
        ..changing_authority()
    };
    let (handler, store, _dir, body) = on(&road, false);
    let positional = r#"[1,"m1#0",[["m0","k","p","lineage",""],["of-a-newer-build","k","p","lineage",""]],[],false]"#;
    store
        .with_fenced_conn_for_test(|tx| {
            tx.execute("UPDATE cache_state SET core_state = ?1", [positional])
        })
        .unwrap();
    owe_a_side_channel_item(&store);
    refuses(&handler, &store, body).await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_refusal_comes_ahead_of_the_answers_that_ask_for_another_request() {
    let gone = json!({ "boundary": { "mid": "m1", "sequence": 99 } });
    let of_a_subagent = merged(switched(), &json!({ "is_subagent": true }));
    let malformed = merged(switched(), &json!({ "descent_edge_id": 0 }));
    let misplaced = json!({ "boundary": { "mid": "m2", "sequence": 1 } });
    for (body, expected) in [
        (gone, "BOUNDARY_UNKNOWN"),
        (of_a_subagent, "PASSTHROUGH"),
        (malformed, "PASSTHROUGH"),
        (misplaced, "invalid_params"),
    ] {
        let road = Road {
            body,
            ..Road::default()
        };
        let (handler, _store, _dir, body) = on(&road, false);
        let answer = match call_transform_outcome(&handler, body).await {
            PreparedOutcome::Response(bytes) => {
                let served: Value = serde_json::from_slice(&bytes).unwrap();
                served["action"].as_str().unwrap().to_owned()
            }
            refused => error_frame(refused).0,
        };
        assert_eq!(answer, expected);
        let (handler, store, _dir, body) = on(&road, true);
        refuses(&handler, &store, body).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn each_refused_session_counts_once() {
    let (handler, store, dir, body) = on(&Road::default(), true);
    let project = dir.path().join("project");
    handler.bind_route(test_route(8), binding(project.to_str().unwrap(), "child"));
    plant(&store, "child", true, "", &json!({ "initialized": false }));
    let of_child = merged(
        body.clone(),
        &json!({ "session_id": "child", "is_subagent": true }),
    );
    for (channel, body, count) in [(7, &body, 1), (8, &of_child, 2), (7, &body, 2)] {
        let outcome = handler
            .handle_transform_applied_for_test(test_route(channel), body.clone())
            .await;
        assert_eq!(error_frame(outcome).0, "session_state_unsupported");
        assert_eq!(unsupported_sessions(&handler.health().await), count);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_core_that_this_build_cannot_decode_is_not_reset() {
    let window = Road {
        messages: turns(&["m2", "m3"]),
        ..Road::default()
    };
    for road in [changing_authority(), window] {
        let (handler, store, _dir, body) = on(&road, false);
        damage(&store, "ses", UNDECODABLE);
        let before = stored_rows(&store);
        let (code, message) = error_frame(call_transform_outcome(&handler, body).await);
        assert_eq!(code, "transform_failed", "{message}");
        assert_eq!(changed(&before, &store), []);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_of_fold_authority_resets_a_known_shape_that_is_no_valid_set() {
    let no_m1: Damage = ("core_state", r#""key":"m1""#, r#""key":"red:m1#0""#);
    let no_fold: Damage = ("meta", r#""initialized":true"#, r#""initialized":false"#);
    for known in [no_m1, no_fold] {
        let (handler, store, _dir, body) = on(&changing_authority(), false);
        damage(&store, "ses", known);
        call_transform_request(&handler, body).await;
        let reset = last_recut(&store);
        assert!(reset.starts_with("fold authority reset"), "{known:?}");
    }
}

/// A newer build can write more in a shape of its own than the frozen set: the rows of the session's messages, which the look for
/// transient answers reads ahead of the pass, and the cut that the window's resolution reads beside the set. And its metadata can
/// stand there as no text. A daemon that answers by one of them tells the person of a failed pass. The session has withheld
/// something, so the look runs under each list.
#[tokio::test(flavor = "current_thread")]
async fn an_unknown_shape_is_refused_by_its_name_whatever_else_does_not_decode() {
    let known = r#""initialized":true"#;
    let another_cut = format!(r#"{known},"deferred_coverage_cut":{{"revert_epoch":"later"}}"#);
    for (what, tools) in ["rows", "cut", "blob"]
        .into_iter()
        .flat_map(|what| lists().map(|tools| (what, tools)))
    {
        let road = Road {
            body: json!({ "boundary": { "mid": "m1", "sequence": 1 } }),
            meta: json!({ "eidnara_folds": true, "has_withheld": true }),
            ..changing_authority()
        };
        let (handler, store, _dir, body) = on_a_route_that_lists(tools, &road, true);
        match what {
            "rows" => {
                plant_identities(
                    &store,
                    "ses",
                    "m2",
                    r#"[{"kind_tag":{"of-a-newer-build":1}}]"#,
                );
            }
            "cut" => damage(&store, "ses", ("meta", known, &another_cut)),
            _ => {
                let blob = "UPDATE cache_state SET meta = CAST(meta AS BLOB)";
                let changed = store.with_fenced_conn_for_test(|tx| tx.execute(blob, []));
                assert_eq!(changed.unwrap(), 1);
            }
        }
        refuses(&handler, &store, body).await;
    }
}

/// The row that hid the shape is deleted between the read that fails on it and the one that asks for its shape. The pass of a
/// route with no list goes by the session as it stands then, a new one that knows no boundary. A daemon that tells the error of the first read
/// answers `transform_failed`, which neither the row nor its deletion gives.
#[tokio::test(flavor = "current_thread")]
async fn a_shape_whose_row_is_deleted_meanwhile_is_no_failed_pass() {
    let known = r#""initialized":true"#;
    let another_cut = format!(r#"{known},"deferred_coverage_cut":{{"revert_epoch":"later"}}"#);
    let road = Road {
        body: json!({ "boundary": { "mid": "m1", "sequence": 1 } }),
        ..changing_authority()
    };
    let (handler, store, _dir, body) = on_a_route_that_lists(Default::default(), &road, true);
    damage(&store, "ses", ("meta", known, &another_cut));
    let deleting = Arc::clone(&store);
    crate::transform::install_transform_attempt_hook("coverage_failed:ses", move || {
        let delete = "DELETE FROM cache_state WHERE session_id = 'ses'";
        let gone = deleting.with_fenced_conn_for_test(|tx| tx.execute(delete, []));
        assert_eq!(gone.unwrap(), 1);
    });
    let answer = call_transform_request(&handler, body).await;
    assert_eq!(answer["action"], "BOUNDARY_UNKNOWN");
}

/// With an empty list a session that has withheld something fails on its own unread rows, whatever its request declares. A daemon
/// that resolves the window first tells the plugin to ask again for a boundary, and the next request fails the same.
#[tokio::test(flavor = "current_thread")]
async fn with_no_list_unread_rows_are_told_ahead_of_a_stale_boundary() {
    let road = Road {
        body: json!({ "boundary": { "mid": "m1", "sequence": 9 } }),
        meta: json!({ "eidnara_folds": true, "has_withheld": true }),
        ..changing_authority()
    };
    let (handler, store, _dir, body) = on_a_route_that_lists(Default::default(), &road, false);
    let stale = call_transform_request(&handler, body.clone()).await;
    assert_eq!(stale["action"], "BOUNDARY_UNKNOWN");
    plant_identities(&store, "ses", "m2", "[true]");
    let unread = call_transform_outcome(&handler, body).await;
    assert_eq!(error_frame(unread).0, "transform_failed");
}

fn plant_identities(store: &MemoryStore, session: &str, mid: &str, identities: &str) {
    let row = [session, mid, identities];
    let insert = "INSERT INTO block_identities (session_id, mid, identities) VALUES (?1, ?2, ?3)";
    let planted = store.with_fenced_conn_for_test(|tx| tx.execute(insert, row));
    assert_eq!(planted.unwrap(), 1);
}

const STORED_WORDS: &str = "amber lantern folds seven quiet maps";

/// A text stands where this build reads a number, a member of a set or an object. A pass is refused with the kind of the error,
/// whatever the route lists, and no answer, no trace and no other call on the session tells the text. serde's own message
/// quotes it.
#[tokio::test(flavor = "current_thread")]
async fn no_answer_quotes_what_a_row_that_does_not_decode_holds() {
    let known = r#""newest_live_ordinal":3"#;
    let of_meta = format!(r#""newest_live_ordinal":"{STORED_WORDS}""#);
    let of_core = format!(r#""durability_class":"{STORED_WORDS}""#);
    for done in [
        ("meta", known, &*of_meta),
        ("core_state", r#""durability_class":"lineage""#, &*of_core),
        ("identities", "", ""),
    ] {
        for tools in lists() {
            let (handler, store, _dir, body) =
                on_a_route_that_lists(tools, &Road::default(), false);
            if done.0 == "identities" {
                plant_identities(&store, "ses", "m2", &format!(r#"["{STORED_WORDS}"]"#));
            } else {
                damage(&store, "ses", done);
            }
            let before = stored_rows(&store);
            let (code, message) = error_frame(call_transform_outcome(&handler, body).await);
            assert_eq!(code, "transform_failed", "{done:?}: {message}");
            assert!(message.contains("does not decode: Data error"), "{message}");
            let trace = store.load_pass_trace("ses").unwrap().unwrap();
            assert_eq!((trace.receive_count, trace.reject_count), (1, 1));
            let named = trace.last_reject_error.unwrap();
            assert!(!format!("{message} {named}").contains(STORED_WORDS));
            assert_eq!(changed(&before, &store), [], "{done:?}");
            assert_eq!(unsupported_sessions(&handler.health().await), 0);
            for (method, more) in [
                ("session.status", json!({})),
                ("session.recomp", json!({ "command_id": "c1" })),
                ("session.wrapup", json!({ "command_id": "c2" })),
                ("session.flush", json!({ "command_id": "c3" })),
                (
                    "todo_state.set",
                    json!({ "state_json": "[]", "owner_message_id": "m2" }),
                ),
                (
                    "state_sync",
                    json!({ "shadow_generation": 0, "expected_shadow_seq": 1 }),
                ),
                ("transform.boundary", json!({})),
            ] {
                let call = merged(json!({ "method": method, "session_id": "ses" }), &more);
                let answer = match handler.dispatch_value(test_route(7), call).await {
                    PreparedOutcome::Error { code, message } => format!("{code}: {message}"),
                    PreparedOutcome::Response(answer) => {
                        String::from_utf8(answer.to_vec()).unwrap()
                    }
                    other => panic!("{method}: {other:?}"),
                };
                assert!(!answer.contains(STORED_WORDS), "{method}: {answer}");
            }
        }
    }
}

/// A pass that descends from nothing does not read the whole row of its session, so with an empty list it is handed through over
/// one that does not decode. A route that lists a tool refuses it: the window can hold an answer that the row alone told of. A
/// row that the store cannot read at all refuses a pass on each route: with an empty list ahead of the window's own answer, as of
/// a boundary that is gone, and where a tool is listed behind it.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_that_descends_from_nothing_goes_by_the_list_over_a_row_that_does_not_decode() {
    let of_a_subagent = merged(switched(), &json!({ "is_subagent": true }));
    let malformed = merged(switched(), &json!({ "descent_edge_id": 0 }));
    let gone = json!({ "boundary": { "mid": "m1", "sequence": 99 } });
    let (undecodable, unreadable) = (
        "replace(meta, '\"cfg0\"', '7')",
        "replace(meta, 'cfg0', CAST(x'ff' AS TEXT))",
    );
    let failed = "transform_failed";
    for (over, change, with_no_list, with_a_list) in [
        (&of_a_subagent, undecodable, "PASSTHROUGH", failed),
        (&malformed, undecodable, "PASSTHROUGH", failed),
        (&of_a_subagent, unreadable, failed, failed),
        (&malformed, unreadable, failed, failed),
        (&gone, undecodable, "BOUNDARY_UNKNOWN", "BOUNDARY_UNKNOWN"),
        (&gone, unreadable, failed, "BOUNDARY_UNKNOWN"),
    ] {
        for (at, tools) in lists().into_iter().enumerate() {
            {
                let road = Road {
                    body: over.clone(),
                    ..Road::default()
                };
                let (handler, store, _dir, body) =
                    on_a_route_that_lists(tools.clone(), &road, false);
                let sql = format!("UPDATE cache_state SET meta = {change}");
                let changed = store.with_fenced_conn_for_test(|tx| tx.execute(&sql, []));
                assert_eq!(changed.unwrap(), 1);
                let told = match call_transform_outcome(&handler, body).await {
                    PreparedOutcome::Response(bytes) => {
                        let served: Value = serde_json::from_slice(&bytes).unwrap();
                        served["action"].as_str().unwrap().to_owned()
                    }
                    refused => error_frame(refused).0,
                };
                let expected = if at == 0 { with_no_list } else { with_a_list };
                assert_eq!(told, expected, "{over}, list {at}, {change}");
            }
        }
    }
}

/// A row of an earlier conversation's messages does not decode, one that the window shows or another, or its text stands there as
/// bytes, which the copy does not read. A descent would copy it
/// into the session, which no pass could then read. So the descent is left for a build that reads the row, as it is where the
/// conversation's own row does not decode or has an unknown shape: the pass goes through, nothing is copied and nothing fenced.
#[tokio::test(flavor = "current_thread")]
async fn unread_rows_of_an_earlier_conversations_messages_are_never_copied() {
    for (done, mid, is_text) in [
        (NO_DAMAGE, "m2", true),
        (NO_DAMAGE, "elsewhere", true),
        (NO_DAMAGE, "elsewhere", false),
        (UNDECODABLE, "m2", true),
        (UNDECODABLE_META, "m2", true),
        (FOREIGN_UNIT, "m2", true),
    ] {
        for tools in lists() {
            let (handler, store, _dir, body) =
                descending_on_a_route_that_lists(tools.clone(), false);
            plant_conversation(&store, "prior", false, json!({}));
            plant_identities(&store, "prior", mid, if is_text { "[true]" } else { "[]" });
            if !is_text {
                let blob = "UPDATE block_identities SET identities = CAST(identities AS BLOB)";
                let changed = store.with_fenced_conn_for_test(|tx| tx.execute(blob, []));
                assert!(changed.unwrap() > 0);
            }
            damage(&store, "prior", done);
            let others = || {
                let mut rows = stored_rows(&store);
                for (_, rows) in &mut rows {
                    rows.retain(|row| !row.starts_with(r#"[Text("ses"), Integer("#));
                }
                rows
            };
            let before = others();
            for _ in 0..2 {
                let answer = call_transform_request(&handler, body.clone()).await;
                assert_eq!(
                    answer["action"], "PASSTHROUGH",
                    "{done:?}, {mid}, {tools:?}"
                );
                assert_eq!(others(), before, "{done:?}, {mid}, {tools:?}");
                assert!(!load(&store).meta.descent_completed, "{done:?}");
            }
            let counters = load(&store).meta.lineage_descent_counters;
            assert_eq!(counters.pending_build_skew, 2, "{done:?}, {mid}, {tools:?}");
        }
    }
}
