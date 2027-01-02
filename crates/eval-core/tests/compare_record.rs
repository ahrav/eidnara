//! The record form of a comparison run and its five scores of cost. The two runs
//! under `testdata/compare/` are written by hand and every figure in them is invented; each expected
//! figure below is worked by hand in the test that uses it.

use std::collections::BTreeSet;

use eval_core::{
    BinaryDigest, COMPARISON_SCORES_SCHEMA, CallOwner, CallsCost, CellDisagreement, CensorReason,
    ComparedBinary, ComparedCheckout, ComparedModelCall, ComparedStages, ComparedStart,
    ComparedToolCall, ComparisonFault, ComparisonKind, ComparisonRecord, ComparisonRefused,
    ComparisonRow, ComparisonStage, LatencySummary, LivedIndex, LivedRun, LivedSandbox,
    LivedSearchRoute, LivedSessions, LivedWaits, MemoryMeans, PercentileBound, Reachability, Stage,
    StageKind, StageText, StoreBytes, StoredMemories, TokensCost, Upkeep, WorkTurn, WorkTurns,
    WorkTurnsBasis, calls_cost, cell_agreement, harness_history, history_upkeep, latency_cost,
    parse_comparison_labels, parse_comparison_manifest, parse_comparison_record, tokens_cost,
    upkeep_cost, upkeep_tokens_cost,
};
use serde_json::{Value, json};

const MANIFEST: &str = include_str!("../testdata/compare/run-invented/manifest.json");
const RECORD: &str = include_str!("../testdata/compare/run-invented/records.jsonl");
const STATED_MANIFEST: &str = include_str!("../testdata/compare/run-invented-stated/manifest.json");
const STATED_RECORD: &str = include_str!("../testdata/compare/run-invented-stated/records.jsonl");
const LABELS: &str = include_str!("../testdata/compare/labels.json");

/// A row that used nothing; each test sets the members it scores.
fn row() -> ComparisonRow {
    let seen = || StageText::Text(String::new());
    ComparisonRow {
        task: "task".to_string(),
        prompt_digest: "0".repeat(64),
        answer: None,
        censored: None,
        ended_by: None,
        elapsed_ms: 0,
        model_calls: Vec::new(),
        tool_calls: Vec::new(),
        stages: ComparedStages {
            capture: seen(),
            retrieval: seen(),
            selection: seen(),
            model_input: seen(),
            own_input: None,
            final_action: seen(),
        },
        upkeep: Upkeep::None,
    }
}

fn model_call(owner: CallOwner) -> ComparedModelCall {
    ComparedModelCall {
        owner,
        tokens_in: Some(1_000),
        cache_read: Some(9_000),
        cache_write: Some(500),
        tokens_out: Some(200),
        elapsed_ms: 1,
    }
}

fn index(file: u64, processor_ms: u64, product_calls: u64) -> Upkeep {
    Upkeep::Index {
        store: StoreBytes {
            file,
            wal: 0,
            shm: 0,
        },
        size: Some(file + 4_096),
        processor_ms,
        product_calls,
    }
}

/// Rejects a summary that drops the censored attempt: over 100, 200 and 400 it would give n 3,
/// and p95 400 as a point.
#[test]
fn a_censored_attempt_stays_in_the_latency_count() {
    let rows = [
        (100, None),
        (200, None),
        (300, Some(CensorReason::Timeout)),
        (400, None),
    ]
    .map(|(elapsed_ms, censored)| ComparisonRow {
        elapsed_ms,
        censored,
        ..row()
    });
    let summary = |rows: &[ComparisonRow]| {
        let latency = latency_cost(rows);
        let percentiles = latency.percentiles.iter();
        let percentiles: Vec<(u8, u64, PercentileBound)> = percentiles
            .map(|percentile| (percentile.p, percentile.value, percentile.bound))
            .collect();
        ((latency.n, latency.censored), percentiles)
    };
    let (point, lower) = (PercentileBound::Point, PercentileBound::Lower);
    let (counts, percentiles) = summary(&rows);
    assert_eq!(counts, (4, 1));
    // p50 is rank 2 of 4: 200, with two completions at or below it. p95 is rank 4 (3.8 rounded
    // up): 400, with three completions at or below it, so the fourth may lie anywhere above.
    assert_eq!(percentiles, [(50, 200, point), (95, 400, lower)]);
    let [_, rank_2, _, rank_4] = [90, 120, 240, 300];
    assert_eq!(
        summary(&fixture_rows()),
        ((4, 1), vec![(50, rank_2, point), (95, rank_4, lower)])
    );
    // A budget's own end is read with its owner.
    let of_budget = r#""censored":"max_tokens_in","ended_by":"product""#;
    let of_budget = planted(RECORD, 1, r#""censored":null"#, of_budget);
    let row = &parse_comparison_record(&of_budget).unwrap().rows[0];
    assert_eq!(row.ended_by, Some(CallOwner::Product));
    let shell_stop = r#""censored":"timeout""#;
    let stopped = planted(RECORD, 1, r#""censored":null"#, shell_stop);
    assert_eq!(
        summary(&parse_comparison_record(&stopped).unwrap().rows),
        ((4, 2), vec![(50, rank_2, lower), (95, rank_4, lower)])
    );
    assert_eq!(
        latency_cost(&[]),
        LatencySummary {
            n: 0,
            censored: 0,
            percentiles: Vec::new(),
        }
    );
}

/// The fixture's four rows, whose figures the score tests add up by hand.
fn fixture_rows() -> Vec<ComparisonRow> {
    parse_comparison_record(RECORD).unwrap().rows
}

/// Rejects a count of every call row, which would give 5 model calls, and one of distinct keys or
/// of rows with a tool call, which would give 1.
#[test]
fn the_products_own_calls_are_not_the_harnesss() {
    let read = ComparedToolCall {
        name: "read".to_string(),
        key: "0".repeat(64),
    };
    let calls = |owners: &[CallOwner]| owners.iter().copied().map(model_call).collect();
    let (harness, product) = (CallOwner::Harness, CallOwner::Product);
    let rows = [
        ComparisonRow {
            model_calls: calls(&[harness, product, harness]),
            tool_calls: vec![read.clone(), read],
            ..row()
        },
        ComparisonRow {
            model_calls: calls(&[harness, product]),
            ..row()
        },
    ];
    let cost = |model_calls, tool_calls| CallsCost {
        model_calls,
        tool_calls,
    };
    assert_eq!(calls_cost(&rows), cost(3, 2));
    let mut spread = rows;
    spread[1].tool_calls = spread[0].tool_calls[..1].to_vec();
    assert_eq!(calls_cost(&spread), cost(3, 2 + 1));
    assert_eq!(calls_cost(&[row()]), cost(0, 0));
    assert_eq!(calls_cost(&fixture_rows()), cost(1 + 2 + 1 + 1, 1));
}

/// Rejects a count of the input alone (1,000), one that leaves out either cache figure (1,500 or
/// 10,000), one that adds the product's call beside it (21,000 and 400), one that reads a single
/// call or row of the four, and one that takes a figure that never arrived for a measured 0.
#[test]
fn cached_tokens_are_tokens_in() {
    let used = |model_calls| {
        tokens_cost(&[ComparisonRow {
            model_calls,
            ..row()
        }])
    };
    let cost = |tokens_in, tokens_out, lower_bound| TokensCost {
        tokens_in,
        tokens_out,
        lower_bound,
    };
    let (harness, product) = (CallOwner::Harness, CallOwner::Product);
    // 1,000 + 9,000 + 500 = 10,500.
    assert_eq!(
        used(vec![model_call(harness), model_call(product)]),
        cost(10_500, 200, false)
    );
    assert_eq!(used(Vec::new()), cost(0, 0, false));
    // A call that was measured at zero is no call that never reported: it counts as a call, and
    // its zeros are exact.
    let mut idle = model_call(harness);
    for figure in [
        &mut idle.tokens_in,
        &mut idle.cache_read,
        &mut idle.cache_write,
        &mut idle.tokens_out,
    ] {
        *figure = Some(0);
    }
    let idle_row = ComparisonRow {
        model_calls: vec![idle],
        ..row()
    };
    assert_eq!(calls_cost(std::slice::from_ref(&idle_row)).model_calls, 1);
    assert_eq!(tokens_cost(&[idle_row]), cost(0, 0, false));
    // In: (400 + 600) + (100 + 1,000 + 50) + (80 + 1,150 + 40) + (90 + 1,270) + (95 + 1,270 + 30)
    // = 1,000 + 1,150 + 1,270 + 1,360 + 1,395 = 6,175. Out: 20 + 15 + 25 + 5 = 65, and the third
    // row's call was cut off ahead of its output figure.
    let mut rows = fixture_rows();
    assert_eq!(tokens_cost(&rows), cost(6_175, 65, true));
    rows[2].model_calls[0].tokens_out = Some(0);
    assert_eq!(tokens_cost(&rows), cost(6_175, 65, false));
    // Each of the four figures can be the one that never arrived; the product's are not counted.
    type Figure = fn(&mut ComparedModelCall) -> &mut Option<u64>;
    let figures: [(Figure, u64, u64); 4] = [
        (|call| &mut call.tokens_in, 9_500, 200),
        (|call| &mut call.cache_read, 1_500, 200),
        (|call| &mut call.cache_write, 10_000, 200),
        (|call| &mut call.tokens_out, 10_500, 0),
    ];
    for (figure, tokens_in, tokens_out) in figures {
        let cut_off = |owner| {
            let mut call = model_call(owner);
            *figure(&mut call) = None;
            call
        };
        assert_eq!(
            used(vec![cut_off(harness)]),
            cost(tokens_in, tokens_out, true)
        );
        assert_eq!(used(vec![cut_off(product)]), cost(0, 0, false));
    }
    let mut unbounded = model_call(harness);
    unbounded.tokens_in = Some(u64::MAX);
    assert_eq!(
        used(vec![unbounded, model_call(harness)]),
        cost(u64::MAX, 400, true)
    );
}

/// Rejects a sum over every call (6,485 and 87 on the fixture), the harness's own sum (6,175 and
/// 65), a count of the product's calls in place of their tokens, a missing figure read as zero,
/// a lower bound taken from a call of the other owner, a sum past `u64` taken for exact, and a sum
/// that leaves out a row that was cut off.
#[test]
fn the_products_calls_have_tokens_of_their_own() {
    let cost = |tokens_in, tokens_out, lower_bound| TokensCost {
        tokens_in,
        tokens_out,
        lower_bound,
    };
    // The fixture's product calls stand in its first and its last row: 150 + 160 = 310 in, with no
    // cached token, and 10 + 12 = 22 out. The harness's call that was cut off is none of them.
    let fixture = parse_comparison_record(RECORD).unwrap();
    assert_eq!(upkeep_tokens_cost(&fixture), cost(310, 22, true));
    assert_eq!(
        upkeep_tokens_cost(&listing(&fixture, Vec::new())),
        cost(310, 22, false)
    );
    assert_eq!(tokens_cost(&fixture_rows()), cost(6_175, 65, true));
    // The same calls beside a log.
    let keyed = record_of("keyed", [r#"{"log":{"bytes":900}}"#; 4]);
    let keyed = parse_comparison_record(&keyed).unwrap();
    assert_eq!(upkeep_tokens_cost(&keyed), cost(310, 22, false));
    let (harness, product) = (CallOwner::Harness, CallOwner::Product);
    let used = |model_calls| {
        let rows = vec![ComparisonRow {
            model_calls,
            ..row()
        }];
        let record = ComparisonRecord {
            rows,
            ..fixture.clone()
        };
        upkeep_tokens_cost(&listing(&record, Vec::new()))
    };
    // 1,000 + 9,000 + 500 = 10,500 a call.
    assert_eq!(
        used(vec![
            model_call(product),
            model_call(harness),
            model_call(product)
        ]),
        cost(21_000, 400, false)
    );
    assert_eq!(used(vec![model_call(harness)]), cost(0, 0, false));
    // A sum that is `u64::MAX` is exact, and one past it is a lower bound.
    let mut unbounded = model_call(product);
    unbounded.tokens_in = Some(u64::MAX);
    (unbounded.cache_read, unbounded.cache_write) = (Some(0), Some(0));
    assert_eq!(used(vec![unbounded.clone()]), cost(u64::MAX, 200, false));
    assert_eq!(
        used(vec![unbounded, model_call(product)]),
        cost(u64::MAX, 400, true)
    );
    // What the calls wrote can pass `u64` as well.
    let mut wrote = model_call(product);
    wrote.tokens_out = Some(u64::MAX);
    assert_eq!(
        used(vec![wrote, model_call(product)]),
        cost(21_000, u64::MAX, true)
    );
    let mut cut_off = model_call(product);
    cut_off.tokens_out = None;
    assert_eq!(used(vec![cut_off.clone()]), cost(10_500, 0, true));
    assert_eq!(
        tokens_cost(&[ComparisonRow {
            model_calls: vec![cut_off],
            ..row()
        }]),
        cost(0, 0, false)
    );
    // Each figure of what a call read can be the one that never arrived: 10,500 less the 1,000,
    // the 9,000 or the 500.
    for (unread, tokens_in) in [9_500, 1_500, 10_000].into_iter().enumerate() {
        let mut call = model_call(product);
        let read = [
            &mut call.tokens_in,
            &mut call.cache_read,
            &mut call.cache_write,
        ];
        *read[unread] = None;
        assert_eq!(used(vec![call]), cost(tokens_in, 200, true));
    }
    // A row that its deadline cut off adds its product calls as any other row does.
    let rows = vec![ComparisonRow {
        censored: Some(CensorReason::HardDeadlineMs),
        model_calls: vec![model_call(product)],
        ..row()
    }];
    let stopped = listing(&ComparisonRecord { rows, ..fixture }, Vec::new());
    assert_eq!(upkeep_tokens_cost(&stopped), cost(10_500, 200, false));
}

/// `record` with `calls` as those that Eidnara took for the turns of history.
fn listing(record: &ComparisonRecord, calls: Vec<ComparedModelCall>) -> ComparisonRecord {
    let mut record = record.clone();
    record.head.run.get_or_insert_default().history_calls = Some(calls);
    record
}

/// Rejects a cost that leaves out the calls behind the turns of history, as the build of before did
/// (310 and 22, and 2 calls), one that reads a record without the list as one with no such call, and
/// one that takes a figure which never arrived in the history for none.
#[test]
fn what_eidnara_cost_holds_the_calls_of_the_history() {
    let fixture = parse_comparison_record(RECORD).unwrap();
    let of = |record: &ComparisonRecord| {
        let calls = match upkeep_cost(record) {
            Some(Upkeep::Index { product_calls, .. }) => product_calls,
            other => panic!("{other:?}"),
        };
        let TokensCost {
            tokens_in,
            tokens_out,
            lower_bound,
        } = upkeep_tokens_cost(record);
        let history = history_upkeep(record);
        let history =
            history.map(|of| (of.product_calls, of.tokens.tokens_in, of.tokens.tokens_out));
        (calls, tokens_in, tokens_out, lower_bound, history)
    };
    assert_eq!(of(&fixture), (2, 310, 22, true, None));
    // Each call reads 10,500 tokens and writes 200. One of them is the harness's own, of a harness
    // with the tools alone.
    let (harness, product) = (CallOwner::Harness, CallOwner::Product);
    let calls = vec![
        model_call(product),
        model_call(product),
        model_call(harness),
    ];
    let listed = listing(&fixture, calls.clone());
    let all = (2 + 3, 310 + 31_500, 22 + 600, false, Some((3, 31_500, 600)));
    assert_eq!(of(&listed), all);
    // The harness's own is an estimate, and no other.
    let estimated = |calls| history_upkeep(&listing(&fixture, calls)).unwrap().estimated;
    assert!(estimated(calls.clone()) && !estimated(vec![model_call(product)]));
    // None of them is a call of the harness for a task.
    assert_eq!(tokens_cost(&listed.rows), tokens_cost(&fixture.rows));
    let mut cut = calls;
    cut[1].tokens_out = None;
    let all = (5, 31_810, 422, true, Some((3, 31_500, 400)));
    assert_eq!(of(&listing(&fixture, cut)), all);
    assert_eq!(
        of(&listing(&fixture, Vec::new())),
        (2, 310, 22, false, Some((0, 0, 0)))
    );
}

/// Rejects a cost of the history that leaves out what the harness asked for itself, one that adds it to
/// the product's or to the tasks', and a record without the list that reads as one with no such call.
#[test]
fn what_the_harness_asked_for_itself_in_the_history_is_a_figure_of_its_own() {
    let fixture = parse_comparison_record(RECORD).unwrap();
    assert_eq!(harness_history(&fixture), None);
    let with = |calls| {
        let mut record = listing(&fixture, Vec::new());
        let run = record.head.run.as_mut().unwrap();
        run.harness_history_calls = Some(calls);
        record
    };
    let cost = |tokens_in, tokens_out, lower_bound| TokensCost {
        tokens_in,
        tokens_out,
        lower_bound,
    };
    let own = |record: &ComparisonRecord| {
        let of = harness_history(record).unwrap();
        (of.model_calls, of.tokens)
    };
    let mut calls = vec![
        model_call(CallOwner::Harness),
        model_call(CallOwner::Harness),
    ];
    let listed = with(calls.clone());
    assert_eq!(own(&listed), (2, cost(21_000, 400, false)));
    let without = listing(&fixture, Vec::new());
    assert_eq!(upkeep_tokens_cost(&listed), upkeep_tokens_cost(&without));
    assert_eq!(tokens_cost(&listed.rows), tokens_cost(&without.rows));
    calls[0].tokens_out = None;
    assert_eq!(own(&with(calls)), (2, cost(21_000, 200, true)));
    assert_eq!(own(&with(Vec::new())), (0, cost(0, 0, false)));
}

/// Rejects a sum of the cumulative readings, 13,312 bytes and 320 ms, a count of the last row's
/// product call alone, and the largest reading in place of the last.
#[test]
fn upkeep_is_the_last_reading_and_the_sum_of_the_products_calls() {
    let lived = |readings: Vec<Upkeep>| {
        let row = |upkeep| ComparisonRow { upkeep, ..row() };
        let rows = readings.into_iter().map(row).collect();
        upkeep_cost(&ComparisonRecord {
            rows,
            ..parse_comparison_record(RECORD).unwrap()
        })
    };
    assert_eq!(
        lived(vec![index(5_120, 120, 1), index(8_192, 200, 1)]),
        Some(index(8_192, 200, 2))
    );
    let read = |file, wal, shm, processor_ms, product_calls| Upkeep::Index {
        store: StoreBytes { file, wal, shm },
        size: None,
        processor_ms,
        product_calls,
    };
    assert_eq!(
        lived(vec![
            read(8_192, 1_024, 512, 120, 2),
            read(4_096, 1_152, 128, 200, 1)
        ]),
        Some(read(4_096, 1_152, 128, 200, 2 + 1))
    );
    let log = |bytes| Upkeep::Log { bytes };
    assert_eq!(lived(vec![log(700), log(900), log(800)]), Some(log(800)));
    assert_eq!(lived(vec![Upkeep::None, Upkeep::None]), Some(Upkeep::None));
    assert_eq!(lived(Vec::new()), None);
    // The fixture's write-ahead log shrinks from 2,048 bytes to 0 at the last task, and its rows
    // hold 1, 0, 0 and 1 calls of the product.
    let fixture = parse_comparison_record(RECORD).unwrap();
    assert_eq!(upkeep_cost(&fixture), Some(index(8_192, 21, 2)));
}

/// `text` with the first `from` on line `line` replaced.
fn planted(text: &str, line: usize, from: &str, to: &str) -> String {
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    assert!(lines[line].contains(from), "line {line} lacks {from}");
    lines[line] = lines[line].replacen(from, to, 1);
    lines.concat()
}

fn record_of(means: &str, upkeep: [&str; 4]) -> String {
    let mut text = planted(
        RECORD,
        0,
        r#""means":"eidnara""#,
        &format!(r#""means":"{means}""#),
    );
    for (line, kept) in (1..).zip(upkeep) {
        let row = text.lines().nth(line).unwrap();
        let from = row[row.find(r#"{"index""#).unwrap()..row.len() - 1].to_string();
        text = planted(&text, line, &from, kept);
    }
    text
}

#[test]
fn a_reader_that_takes_index_upkeep_alone_fails_on_the_other_kinds() {
    let kept = |means, upkeep| {
        let record = parse_comparison_record(&record_of(means, upkeep)).unwrap();
        upkeep_cost(&record)
    };
    assert_eq!(kept("none", [r#""none""#; 4]), Some(Upkeep::None));
    let log = [600, 700, 900, 800].map(|bytes| format!(r#"{{"log":{{"bytes":{bytes}}}}}"#));
    assert_eq!(
        kept("keyed", log.each_ref().map(String::as_str)),
        Some(Upkeep::Log { bytes: 800 })
    );
}

/// Rejects a reader that holds the kind of upkeep to the first row's alone, so that the harness
/// alone can score an index, one that settles a kind for Eidnara turned off, and one that lets a
/// row's two statements of the product's calls differ.
#[test]
fn upkeep_that_contradicts_the_means_or_the_rows_own_calls_is_refused() {
    let index =
        r#"{"index":{"store":{"file":1,"wal":0,"shm":0},"processor_ms":1,"product_calls":0}}"#;
    let (none, log) = (r#""none""#, r#"{"log":{"bytes":1}}"#);
    for (means, upkeep, row) in [
        ("none", [log; 4], 1),
        ("none", [index; 4], 1),
        ("none", [none, none, none, log], 4),
        ("keyed", [none; 4], 1),
        ("keyed", [index; 4], 1),
        ("eidnara", [none; 4], 1),
        ("eidnara", [log; 4], 1),
        ("eidnara_off", [none, log, log, log], 2),
        ("eidnara_light", [none; 4], 1),
        ("eidnara_no_notes", [log; 4], 1),
    ] {
        assert_eq!(
            parse_comparison_record(&record_of(means, upkeep)),
            Err(refusal(row, "upkeep", ComparisonFault::Value))
        );
    }
    let off = planted(RECORD, 0, r#""eidnara""#, r#""eidnara_off""#);
    for text in [
        off.clone(),
        record_of("eidnara_off", [none; 4]),
        record_of("eidnara_off", [log; 4]),
        planted(RECORD, 0, r#""eidnara""#, r#""eidnara_light""#),
        planted(RECORD, 0, r#""eidnara""#, r#""eidnara_no_notes""#),
    ] {
        assert!(parse_comparison_record(&text).is_ok());
    }
    // The first row lists one call of the product, and the second none. The fourth row's reading
    // of 21 stands behind one of 15.
    for (row, from, to, member) in [
        (
            1,
            r#""product_calls":1"#,
            r#""product_calls":0"#,
            "product_calls",
        ),
        (
            1,
            r#""product_calls":1"#,
            r#""product_calls":2"#,
            "product_calls",
        ),
        (
            2,
            r#""product_calls":0"#,
            r#""product_calls":1"#,
            "product_calls",
        ),
        (
            4,
            r#""processor_ms":21"#,
            r#""processor_ms":14"#,
            "processor_ms",
        ),
    ] {
        for text in [RECORD, &off] {
            assert_eq!(
                parse_comparison_record(&planted(text, row, from, to)),
                Err(refusal(row, member, ComparisonFault::Value))
            );
        }
    }
}

fn refusal(row: usize, member: &str, fault: ComparisonFault) -> ComparisonRefused {
    ComparisonRefused {
        row,
        member: Some(member.to_string()),
        fault,
    }
}

/// The fixture as another means of the same cell left it, with one planted difference.
fn other_means(line: usize, from: &str, to: &str) -> ComparisonRecord {
    let mut record = parse_comparison_record(&planted(RECORD, line, from, to)).unwrap();
    record.head.means = MemoryMeans::Keyed;
    record
}

/// Rejects a comparison that reads fewer than the five inputs, one that names another input, one
/// that compares the first task's prompt or the first and last record alone, and a head that
/// leaves an input out.
#[test]
fn records_of_one_cell_that_differ_in_a_fixed_input_are_refused_by_its_name() {
    let fixture = parse_comparison_record(RECORD).unwrap();
    let agreement = |other: ComparisonRecord| cell_agreement(&[fixture.clone(), other]);
    let differs = |member| Err(CellDisagreement::Head { member });
    for (input, from, to) in [
        ("time", r#""digest":"a1"#, r#""digest":"ff"#),
        ("permissions", r#""digest":"b2"#, r#""digest":"ff"#),
        ("evidence", r#""digest":"c3"#, r#""digest":"ff"#),
        ("model", r#""digest":"d4"#, r#""digest":"ff"#),
        ("budget", r#""max_tool_calls":8"#, r#""max_tool_calls":9"#),
        ("budget", r#"_tokens":32000"#, r#"_tokens":32001"#),
    ] {
        assert_eq!(agreement(other_means(0, from, to)), differs(input));
        let head = RECORD.lines().next().unwrap();
        let mut head: serde_json::Value = serde_json::from_str(head).unwrap();
        head["fixed"].as_object_mut().unwrap().remove(input);
        assert_eq!(
            parse_comparison_record(&head.to_string()),
            Err(refusal(0, input, ComparisonFault::MissingMember))
        );
    }

    let prompt = |task: &str| {
        let task = task.to_string();
        Err(CellDisagreement::Prompt { task })
    };
    let other_words = other_means(3, r#""prompt_digest":"03"#, r#""prompt_digest":"ff"#);
    assert_eq!(agreement(other_words), prompt("task-3"));
    let mut one_task_short = fixture.clone();
    one_task_short.rows.pop();
    one_task_short.head.tasks = 3;
    assert_eq!(agreement(one_task_short.clone()), prompt("task-4"));
    assert_eq!(
        cell_agreement(&[one_task_short, fixture.clone()]),
        prompt("task-4")
    );

    // The controls: the same inputs under another means agree, in another order of the tasks and
    // with another value stated under one digest. A record of another cell is refused.
    let mut reordered = other_means(0, "invented-model", "invented-model-restated");
    reordered.rows.reverse();
    assert_eq!(agreement(reordered.clone()), Ok(()));
    let mut restated = fixture.clone();
    let fixed = &mut restated.head.fixed;
    (fixed.time.value, fixed.model.value) = (None, None);
    fixed.permissions.value = Some("restated".into());
    fixed.evidence.value = Some("restated".into());
    assert_eq!(agreement(restated), Ok(()));
    assert_eq!(cell_agreement(&[]), Ok(()));
    for (member, from, to) in [
        ("harness", "invented-harness", "another-harness"),
        ("workflow", "invented-workflow", "another-workflow"),
        ("age", "fresh", "aged"),
    ] {
        let other_cell = other_means(0, from, to);
        assert_eq!(
            cell_agreement(&[
                fixture.clone(),
                reordered.clone(),
                other_cell,
                reordered.clone()
            ]),
            differs(member)
        );
    }
}

/// Rejects a writer or reader that changes a byte, and one that makes an optional member required
/// or writes an absent one as null.
#[test]
fn the_form_writes_back_byte_for_byte() {
    let revision = "  \"host_revision\": \"invented\",\n";
    let present = "  \"build\": {\n    \"kind\": \"present\",\n    \"sha256\": \"".to_string()
        + &"0a".repeat(32)
        + "\"\n  },\n";
    let build_at = MANIFEST.find("  \"build\"").unwrap()..MANIFEST.find(revision).unwrap();
    let mut built = MANIFEST.to_string();
    built.replace_range(build_at, &present);
    for text in [MANIFEST, &planted(MANIFEST, 6, revision, ""), &built] {
        let manifest = parse_comparison_manifest(text).unwrap();
        assert_eq!(manifest.kind, None);
        let written = serde_json::to_string_pretty(&manifest).unwrap();
        assert_eq!(written + "\n", text);
    }
    let record = parse_comparison_record(RECORD).unwrap();
    let mut written = serde_json::to_string(&record.head).unwrap() + "\n";
    for row in &record.rows {
        written += &(serde_json::to_string(row).unwrap() + "\n");
    }
    assert_eq!(written, RECORD);
    // The two kinds of upkeep that the fixture's one record cannot hold beside its own.
    let others = r#"["none",{"log":{"bytes":900}}]"#;
    let read: Vec<Upkeep> = serde_json::from_str(others).unwrap();
    assert_eq!(read, [Upkeep::None, Upkeep::Log { bytes: 900 }]);
    assert_eq!(serde_json::to_string(&read).unwrap(), others);
}

/// Rejects a type of the form that is open to a member it does not know.
#[test]
fn an_unknown_member_is_refused_by_its_row_and_name_and_not_its_value() {
    let note = r#""note":"PLANTED","#;
    let refused = |outcome: ComparisonRefused, row| {
        assert!(!format!("{outcome}").contains("PLANTED"), "{outcome}");
        assert_eq!(
            outcome,
            refusal(row, "note", ComparisonFault::UnknownMember)
        );
    };
    // Each names the first member of an object of the form.
    for first in [
        r#""schema""#,
        r#""kind""#,
        r#""time""#,
        r#""digest""#,
        r#""task_budgets""#,
        r#""max_model_calls""#,
        r#""name""#,
        r#""id""#,
        r#""rule""#,
        r#""harness""#,
    ] {
        let text = MANIFEST.replacen(first, &format!("{note}{first}"), 1);
        refused(parse_comparison_manifest(&text).unwrap_err(), 0);
    }
    for (row, first) in [
        (0, r#""schema""#),
        (0, r#""max_model_calls""#),
        (1, r#""task""#),
        (2, r#""owner""#),
        (2, r#""name""#),
        (3, r#""capture""#),
        (4, r#""store""#),
        (4, r#""file""#),
    ] {
        let text = planted(RECORD, row, first, &format!("{note}{first}"));
        refused(parse_comparison_record(&text).unwrap_err(), row);
    }
}

/// Rejects a reader that takes a row without its `censored` for a completed task, one that names
/// another member, one that repeats what it refused, and one that calls JSON of the wrong shape no
/// JSON.
#[test]
fn a_refused_value_is_named_by_its_row_and_member_and_not_repeated() {
    let refused = |outcome: ComparisonRefused, row, member| {
        assert!(!format!("{outcome}").contains("PLANTED"), "{outcome}");
        assert_eq!(outcome, refusal(row, member, ComparisonFault::Value));
    };
    for (from, to, member) in [
        ("eval-compare-manifest/v1", "PLANTED", "schema"),
        ("whole_word", "PLANTED", "rule"),
        (r#""whole_word""#, r#"{"PLANTED":1}"#, "rule"),
        (
            r#""eval-compare-manifest/v1""#,
            r#"{"PLANTED":1}"#,
            "schema",
        ),
        (r#""keyed""#, r#"{"PLANTED":1}"#, "means"),
        (r#""fresh""#, r#"{"PLANTED":1}"#, "age"),
        (
            "\"kind\": \"absent\",\n    \"reason\": \"an invented run has no build\"",
            "\"reason\": [\"PLANTED\"], \"kind\": \"absent\"",
            "kind",
        ),
        (
            r#""an invented run has no build""#,
            r#"["PLANTED"]"#,
            "reason",
        ),
        (r#""invented""#, "null", "host_revision"),
        ("\"0.0.0\"\n    }", "\"{\"\n    }, \"PLANTED\"", "harnesses"),
    ] {
        let text = MANIFEST.replacen(from, to, 1);
        refused(parse_comparison_manifest(&text).unwrap_err(), 0, member);
    }
    for (row, from, to, member) in [
        (0, "eval-compare-record/v1", "PLANTED", "schema"),
        (0, r#""digest":"b2"#, r#""digest":"B2"#, "digest"),
        (0, r#""digest":"b2"#, r#""digest":"b"#, "digest"),
        (0, r#""digest":"b2"#, r#""digest":"b2b"#, "digest"),
        (4, r#"digest":"04"#, r#"digest":"0"#, "prompt_digest"),
        (4, r#"digest":"04"#, r#"digest":"040"#, "prompt_digest"),
        (2, r#""key":"e5"#, r#""key":"e"#, "key"),
        (2, r#""key":"e5"#, r#""key":"e5e"#, "key"),
        (0, r#""fresh""#, r#"{"PLANTED":1}"#, "age"),
        (0, r#""eidnara""#, r#"{"PLANTED":1}"#, "means"),
        (1, r#""harness""#, r#"{"PLANTED":1}"#, "owner"),
        (3, r#""hard_deadline_ms""#, r#"{"PLANTED":1}"#, "censored"),
        (
            1,
            r#""upkeep""#,
            r#""elapsed_ms":999,"upkeep""#,
            "elapsed_ms",
        ),
        // No call ended a task that nothing ended, or one that its deadline or the shell's own did.
        (
            1,
            r#""censored":null"#,
            r#""censored":null,"ended_by":"product""#,
            "ended_by",
        ),
        (
            3,
            r#""hard_deadline_ms""#,
            r#""hard_deadline_ms","ended_by":"harness""#,
            "ended_by",
        ),
        (
            1,
            r#""censored":null"#,
            r#""censored":"timeout","ended_by":"harness""#,
            "ended_by",
        ),
        (
            1,
            r#""censored":null"#,
            r#""censored":"max_tokens_in","ended_by":null"#,
            "ended_by",
        ),
        (3, r#"_ms":300"#, r#"_ms":299"#, "elapsed_ms"),
        (3, r#"_ms":300"#, r#"_ms":301"#, "elapsed_ms"),
        (0, r#""tasks":4"#, r#""tasks":3"#, "tasks"),
        (0, r#""tasks":4"#, r#""tasks":5"#, "tasks"),
        (
            4,
            r#""prompt_digest":"04"#,
            r#""prompt_digest":"PLANTED"#,
            "prompt_digest",
        ),
        (2, r#""key":"e5"#, r#""key":"E5"#, "key"),
        (3, r#""hard_deadline_ms""#, r#""PLANTED""#, "censored"),
        (3, r#""hard_deadline_ms""#, "5", "censored"),
        (
            2,
            r#""capture":{"text":""}"#,
            r#""capture":null"#,
            "capture",
        ),
        (
            2,
            r#"{"text":""}"#,
            r#"{"text":"","note":"PLANTED"}"#,
            "text",
        ),
        (2, r#""unseen""#, r#""seen""#, "retrieval"),
        (3, "task-3", "task-1", "task"),
        (
            4,
            r#""product_calls":1}"#,
            r#""product_calls":1},"note":"PLANTED""#,
            "index",
        ),
        (
            2,
            r#"{"file":4096,"wal":2048,"shm":0}"#,
            "[4096,2048,0]",
            "upkeep",
        ),
        // These stand behind an answer that holds a lone quote and a lone brace.
        (
            2,
            r#""elapsed_ms":240"#,
            r#""elapsed_ms":"PLANTED""#,
            "elapsed_ms",
        ),
        (
            2,
            r#"}],"tool_calls""#,
            r#"},"PLANTED"],"tool_calls""#,
            "model_calls",
        ),
        (
            2,
            r#""processor_ms":15"#,
            r#""processor_ms":"PLANTED""#,
            "processor_ms",
        ),
    ] {
        let text = planted(RECORD, row, from, to);
        refused(parse_comparison_record(&text).unwrap_err(), row, member);
    }
    // The upkeep of the last row: another kind than the record's, a kind with nothing in it, and
    // two spellings that the form does not have.
    let last = RECORD.lines().nth(4).unwrap();
    let upkeep = &last[last.find(r#"{"index""#).unwrap()..last.len() - 1];
    for to in [r#""none""#, r#""log""#, "null"] {
        let text = planted(RECORD, 4, upkeep, to);
        refused(parse_comparison_record(&text).unwrap_err(), 4, "upkeep");
    }
    let harness_alone = record_of("none", [r#""none""#; 4]);
    let to = r#""upkeep":{"none":null}"#;
    let text = planted(&harness_alone, 4, r#""upkeep":"none""#, to);
    refused(parse_comparison_record(&text).unwrap_err(), 4, "upkeep");
    let (head, rows) = RECORD.split_once('\n').unwrap();
    let reversed: Vec<&str> = [head].into_iter().chain(rows.lines().rev()).collect();
    let text = reversed.join("\n");
    refused(
        parse_comparison_record(&text).unwrap_err(),
        2,
        "processor_ms",
    );
    // A nullable member that is absent is missing, and is not read as null.
    for (row, from, member) in [
        (4, r#""answer":"unknown","#, "answer"),
        (3, r#""censored":"hard_deadline_ms","#, "censored"),
        (3, r#""tokens_in":90,"#, "tokens_in"),
        (3, r#""cache_read":1270,"#, "cache_read"),
        (3, r#""cache_write":0,"#, "cache_write"),
        (3, r#""tokens_out":null,"#, "tokens_out"),
    ] {
        assert_eq!(
            parse_comparison_record(&planted(RECORD, row, from, "")),
            Err(refusal(row, member, ComparisonFault::MissingMember))
        );
        let line = RECORD.lines().nth(row).unwrap();
        assert!(serde_json::from_str::<ComparisonRow>(line).is_ok());
        let short = line.replacen(from, "", 1);
        assert!(serde_json::from_str::<ComparisonRow>(&short).is_err());
    }
}

/// The second run's record with one difference planted in its head.
fn stated(from: &str, to: &str) -> String {
    planted(STATED_RECORD, 0, from, to)
}

/// Rejects a member that is required, one that is read and dropped, an open member that refuses a
/// name standing twice or keeps its first, and an agreement that compares what an arm lived.
#[test]
fn a_manifest_and_a_head_state_what_the_run_was() {
    let manifest = parse_comparison_manifest(STATED_MANIFEST).unwrap();
    let written = serde_json::to_string_pretty(&manifest).unwrap();
    assert_eq!(written + "\n", STATED_MANIFEST);
    assert_eq!(manifest.started_at.as_deref(), Some("2026-01-02T03:04:05Z"));
    // The start that was thrown away stands ahead of the run's own, whose end is not written yet.
    let start = |at: &str, kind, cause: &str, end: Option<&str>| ComparedStart {
        started_at: at.to_string(),
        kind,
        cause: cause.to_string(),
        end: end.map(str::to_string),
    };
    let (first, thrown) = (
        Some(ComparisonKind::Development),
        "an invented arm stored no memory",
    );
    let starts = vec![
        start(
            "2026-01-01T02:03:04Z",
            first,
            "the first start",
            Some(thrown),
        ),
        start("2026-01-02T03:04:05Z", None, "an invented cause", None),
    ];
    assert_eq!(manifest.starts, Some(starts));
    let binary = |name: &str, digest| ComparedBinary {
        name: name.to_string(),
        digest,
    };
    let sha256 = "6e".repeat(32);
    let reason = "an invented binary was never built".to_string();
    let binaries = vec![
        binary("invented-daemon", BinaryDigest::Present { sha256 }),
        binary("invented-host", BinaryDigest::Absent { reason }),
    ];
    assert_eq!(manifest.binaries, Some(binaries));
    assert_eq!(manifest.contract_version, Some(2));
    let commit = "5c".repeat(20);
    let clean = true;
    assert_eq!(manifest.checkout, Some(ComparedCheckout { commit, clean }));

    let record = parse_comparison_record(STATED_RECORD).unwrap();
    let head = serde_json::to_string(&record.head).unwrap();
    let row = serde_json::to_string(&record.rows[0]).unwrap();
    assert_eq!(format!("{head}\n{row}\n"), STATED_RECORD);
    let turn = |turn, requests, request_bytes, input_tokens| WorkTurn {
        turn,
        requests,
        request_bytes,
        input_tokens,
    };
    let lived = LivedRun {
        sandbox: Some(LivedSandbox::On),
        search_route: Some(LivedSearchRoute::FixtureScan),
        search_admission: Some(json!({"state": "invented", "waiting": 0})),
        fused_searches: Some(vec![true, false]),
        sessions: Some(LivedSessions {
            count: 2,
            open_ms: 9_000,
            paused_ms: 4_000,
        }),
        waits: Some(LivedWaits {
            turns: 3,
            total_ms: 700,
            longest_ms: 500,
            late: 1,
        }),
        stored_memories: Some(StoredMemories::Count(7)),
        work_turns: Some(WorkTurns {
            basis: WorkTurnsBasis::Estimated,
            turns: vec![turn(1, 2, 2_048, 512), turn(2, 1, 4_096, 1_024)],
        }),
        history_calls: Some(vec![ComparedModelCall {
            owner: CallOwner::Product,
            tokens_in: Some(300),
            cache_read: Some(0),
            cache_write: Some(0),
            tokens_out: None,
            elapsed_ms: 40,
        }]),
        harness_history_calls: Some(vec![ComparedModelCall {
            owner: CallOwner::Harness,
            tokens_in: Some(900),
            cache_read: Some(0),
            cache_write: Some(0),
            tokens_out: Some(40),
            elapsed_ms: 60,
        }]),
        indexes: Some(vec![LivedIndex {
            name: "invented/index".to_string(),
            bytes: 4_096,
            stood_ms: 8_000,
        }]),
    };
    assert_eq!(record.head.run, Some(lived));
    let unseen = r#"{"unseen":"no route counts them"}"#;
    for (from, to) in [
        (r#""on""#, r#""off""#),
        (r#""fixture_scan""#, r#""production""#),
        (r#""fixture_scan""#, r#""tool_mode""#),
        (r#""estimated""#, r#""measured""#),
        (r#"{"count":7}"#, unseen),
        ("[true,false]", "[]"),
        (r#""paused_ms":4000"#, r#""paused_ms":0"#),
        (r#""stood_ms":8000"#, r#""stood_ms":0"#),
        (
            r#""owner":"product","tokens_in":300"#,
            r#""owner":"harness","tokens_in":null"#,
        ),
        (
            r#"{"state":"invented","waiting":0}"#,
            r#""an invented word""#,
        ),
    ] {
        let other = parse_comparison_record(&stated(from, to)).unwrap();
        let run = serde_json::to_string(&other.head.run).unwrap();
        assert!(run.contains(to), "{run}");
        assert_eq!(cell_agreement(&[record.clone(), other]), Ok(()));
    }
    let twice = r#"{"state":"first","state":"last"}"#;
    let twice = stated(r#"{"state":"invented","waiting":0}"#, twice);
    let run = parse_comparison_record(&twice).unwrap().head.run.unwrap();
    assert_eq!(run.search_admission, Some(json!({"state": "last"})));
    let mut unstated = record.clone();
    unstated.head.run = None;
    assert_eq!(cell_agreement(&[record, unstated]), Ok(()));

    // No reader holds the instant to a form, the version to those served, or the checkout to clean.
    let mut form: Value = serde_json::from_str(STATED_MANIFEST).unwrap();
    form["started_at"] = json!("an invented start");
    form["starts"][1]["started_at"] = json!("an invented start");
    form["contract_version"] = json!(0);
    form["checkout"]["clean"] = json!(false);
    assert!(parse_comparison_manifest(&form.to_string()).is_ok());
    let mut form: Value = serde_json::from_str(&head).unwrap();
    form["run"] = json!({});
    assert!(parse_comparison_record(&format!("{form}\n{row}\n")).is_ok());
}

/// Rejects a reader that takes what it does not know, one that takes a null for a member that is
/// left out, one that names the object around a member written as null, one that reads a member
/// left out as a zero, and one that takes a count below zero, a reason that is no text or a commit
/// with a letter past `f`.
#[test]
fn what_the_stated_members_do_not_hold_is_refused_by_name() {
    use ComparisonFault::{MissingMember, UnknownMember};
    let value = ComparisonFault::Value;
    let refused = |outcome: ComparisonRefused, member, fault| {
        assert!(!format!("{outcome}").contains("PLANTED"), "{outcome}");
        assert_eq!(outcome, refusal(0, member, fault));
    };
    let digits = "5c".repeat(20);
    let of = |digits: &str| format!(r#""commit": "{digits}""#);
    let commit = of(&digits);
    for (from, to, member, fault) in [
        (&*commit, r#""note": "PLANTED""#, "note", UnknownMember),
        (
            r#""name": "invented-host""#,
            r#""note": "PLANTED""#,
            "note",
            UnknownMember,
        ),
        (&*commit, &*of(&digits[1..]), "commit", value),
        (&*commit, &*of(&format!("{digits}5")), "commit", value),
        (&*commit, &*of(&digits.to_uppercase()), "commit", value),
        (&*commit, &*of(&"5g".repeat(20)), "commit", value),
        (&*commit, r#""commit": null"#, "commit", value),
        (r#""clean": true"#, r#""clean": "PLANTED""#, "clean", value),
        (
            r#""contract_version": 2"#,
            r#""contract_version": "PLANTED""#,
            "contract_version",
            value,
        ),
        (
            r#""contract_version": 2"#,
            r#""contract_version": -2"#,
            "contract_version",
            value,
        ),
        (
            r#""an invented binary was never built""#,
            r#"["PLANTED"]"#,
            "digest",
            value,
        ),
    ] {
        assert!(STATED_MANIFEST.contains(from), "the manifest lacks {from}");
        let text = STATED_MANIFEST.replacen(from, to, 1);
        refused(parse_comparison_manifest(&text).unwrap_err(), member, fault);
    }
    let mut form: Value = serde_json::from_str(STATED_MANIFEST).unwrap();
    for member in [
        "started_at",
        "starts",
        "binaries",
        "contract_version",
        "checkout",
    ] {
        let held = std::mem::take(&mut form[member]);
        let outcome = parse_comparison_manifest(&form.to_string()).unwrap_err();
        refused(outcome, member, value);
        form[member] = held;
    }
    // A member that a stated form requires is missing by its own name, and is read as no zero.
    let without = |form: &Value, at: &str, member: &str| {
        let mut short = form.clone();
        let around = short.pointer_mut(at).unwrap().as_object_mut().unwrap();
        around.remove(member).unwrap();
        short.to_string()
    };
    for (at, member) in [
        ("/checkout", "commit"),
        ("/checkout", "clean"),
        ("/binaries/1", "name"),
        ("/binaries/1", "digest"),
        ("/starts/0", "started_at"),
        ("/starts/1", "cause"),
    ] {
        let outcome = parse_comparison_manifest(&without(&form, at, member)).unwrap_err();
        refused(outcome, member, MissingMember);
    }
    // The list is of one workflow, and the run's own start is its last.
    for (at, other) in [
        ("/starts", json!([])),
        ("/starts/1/started_at", json!("2026-01-02T03:04:06Z")),
        ("/starts/1/kind", json!("development")),
        (
            "/workflows",
            json!([form["workflows"][0], form["workflows"][0]]),
        ),
    ] {
        let mut changed = form.clone();
        match changed.pointer_mut(at) {
            Some(held) => *held = other,
            None => changed["starts"][1]["kind"] = other,
        }
        let outcome = parse_comparison_manifest(&changed.to_string()).unwrap_err();
        refused(outcome, "starts", value);
    }
    // A `Value` writes `digest` ahead of `name`, so the entry does not end with it.
    form["binaries"][1]["digest"]["reason"] = json!(["PLANTED"]);
    let outcome = parse_comparison_manifest(&form.to_string()).unwrap_err();
    refused(outcome, "reason", value);

    let note = r#""note":"PLANTED","#;
    for first in [r#""sandbox""#, r#""basis""#, r#""turn""#] {
        let text = stated(first, &format!("{note}{first}"));
        let outcome = parse_comparison_record(&text).unwrap_err();
        refused(outcome, "note", UnknownMember);
    }
    for (from, to, member) in [
        (r#""on""#, r#""PLANTED""#, "sandbox"),
        (r#""fixture_scan""#, r#""PLANTED""#, "search_route"),
        (r#""estimated""#, r#""PLANTED""#, "basis"),
        (r#""count":7"#, r#""PLANTED":7"#, "stored_memories"),
        (r#"[true,false]"#, r#"[true,"PLANTED"]"#, "fused_searches"),
        (r#""on""#, "null", "sandbox"),
        (r#""fixture_scan""#, "null", "search_route"),
        (
            r#"{"state":"invented","waiting":0}"#,
            "null",
            "search_admission",
        ),
        (r#"[true,false]"#, "null", "fused_searches"),
        (r#""open_ms":9000"#, r#""open_ms":-9000"#, "open_ms"),
        (r#"{"count":7}"#, "null", "stored_memories"),
        (r#""estimated""#, "null", "basis"),
        (r#""requests":2"#, r#""requests":null"#, "requests"),
        (r#""count":7"#, r#""count":-7"#, "count"),
        (r#""count":7"#, r#""unseen":7"#, "unseen"),
        (r#""turn":1"#, r#""turn":-1"#, "turn"),
        (r#""requests":2"#, r#""requests":-2"#, "requests"),
        (
            r#""request_bytes":2048"#,
            r#""request_bytes":-2048"#,
            "request_bytes",
        ),
        (
            r#""input_tokens":512"#,
            r#""input_tokens":-512"#,
            "input_tokens",
        ),
    ] {
        let outcome = parse_comparison_record(&stated(from, to)).unwrap_err();
        refused(outcome, member, value);
    }
    let (head, row) = STATED_RECORD.split_once('\n').unwrap();
    let mut form: Value = serde_json::from_str(head).unwrap();
    for (at, member) in [
        ("/run/sessions", "paused_ms"),
        ("/run/work_turns", "basis"),
        ("/run/work_turns", "turns"),
        ("/run/work_turns/turns/0", "turn"),
        ("/run/work_turns/turns/0", "requests"),
        ("/run/work_turns/turns/1", "request_bytes"),
        ("/run/work_turns/turns/1", "input_tokens"),
    ] {
        let short = format!("{}\n{row}", without(&form, at, member));
        let outcome = parse_comparison_record(&short).unwrap_err();
        refused(outcome, member, MissingMember);
    }
    // Sessions pause within the time that they stand open.
    for (count, open_ms, paused_ms, is_read) in [
        (2, 9_000, 9_000, true),
        (0, 0, 0, true),
        (2, 9_000, 9_001, false),
        (0, 1, 0, false),
    ] {
        form["run"]["sessions"] =
            json!({"count": count, "open_ms": open_ms, "paused_ms": paused_ms});
        let read = parse_comparison_record(&format!("{form}\n{row}"));
        match is_read {
            true => assert!(read.is_ok()),
            false => refused(read.unwrap_err(), "sessions", value),
        }
    }
    form["run"]["work_turns"] = Value::Null;
    let outcome = parse_comparison_record(&format!("{form}\n{row}")).unwrap_err();
    refused(outcome, "work_turns", value);
    form["run"] = Value::Null;
    let outcome = parse_comparison_record(&format!("{form}\n{row}")).unwrap_err();
    refused(outcome, "run", value);
}

/// Rejects a reader that takes a file cut short, and one that parses a line before it measures it.
#[test]
fn a_file_cut_short_and_a_line_over_the_bound_are_refused() {
    let nameless = |row, fault| {
        Err(ComparisonRefused {
            row,
            member: None,
            fault,
        })
    };
    let cut_at_a_row = &RECORD[..RECORD.trim_end().rfind('\n').unwrap()];
    assert_eq!(
        parse_comparison_record(cut_at_a_row),
        Err(refusal(0, "tasks", ComparisonFault::Value))
    );
    let cut_in_a_row = &RECORD[..RECORD.len() - 10];
    let not_json = ComparisonFault::NotJson;
    let colon_twice = r#"{"schema":"PLANTED":1}"#;
    assert_eq!(parse_comparison_record(colon_twice), nameless(0, not_json));
    assert_eq!(parse_comparison_record(cut_in_a_row), nameless(4, not_json));
    assert_eq!(parse_comparison_record(""), nameless(0, not_json));
    let half_a_pair = planted(RECORD, 1, "The port is 4100.", r"\ud83d");
    assert_eq!(parse_comparison_record(&half_a_pair), nameless(1, not_json));
    let past_f64 = planted(RECORD, 1, r#"_ms":120"#, r#"_ms":1e400"#);
    assert_eq!(parse_comparison_record(&past_f64), nameless(1, not_json));
    let surplus = planted(RECORD, 0, r#""tasks":4"#, r#""tasks":2"#);
    assert_eq!(
        parse_comparison_record(&planted(&surplus, 4, "{", "PLANTED")),
        Err(refusal(0, "tasks", ComparisonFault::Value))
    );
    let no_tasks = planted(RECORD, 0, r#""tasks":4"#, r#""tasks":0"#);
    let head_alone = no_tasks.lines().next().unwrap();
    assert_eq!(parse_comparison_record(head_alone).unwrap().rows, []);
    // A row spelled as an array of its values has no member of its own to name.
    let row: serde_json::Value = serde_json::from_str(RECORD.lines().nth(1).unwrap()).unwrap();
    let order =
        "task prompt_digest answer censored elapsed_ms model_calls tool_calls stages upkeep";
    let spelled: serde_json::Value = order.split(' ').map(|name| row[name].clone()).collect();
    let head = RECORD.lines().next().unwrap();
    assert_eq!(
        parse_comparison_record(&format!("{head}\n{spelled}\n")),
        nameless(1, ComparisonFault::Value)
    );

    // 4 MiB is 4,194,304 bytes; a line of that length is read and one byte more is refused.
    let answer = r#""answer":""#;
    let padded = |length: usize| {
        let padding = "x".repeat(length - RECORD.lines().nth(2).unwrap().len());
        planted(RECORD, 2, answer, &(answer.to_string() + &padding))
    };
    assert!(parse_comparison_record(&padded(4_194_304)).is_ok());
    let over = ComparisonFault::LineOverBound;
    assert_eq!(
        parse_comparison_record(&padded(4_194_305)),
        nameless(2, over)
    );
    assert_eq!(
        parse_comparison_record(&"x".repeat(4_194_305)),
        nameless(0, over)
    );
    let manifest_fault = |text: &str| parse_comparison_manifest(text).unwrap_err().fault;
    assert_eq!(manifest_fault(&"x".repeat(4_194_304)), not_json);
    assert_eq!(manifest_fault(&"x".repeat(4_194_305)), over);
}

#[test]
fn the_five_stages_stand_in_their_order_with_one_source() {
    use ComparisonStage::{Capture, FinalAction, ModelInput, Retrieval, Selection};
    let kinds: Vec<(ComparisonStage, StageKind)> = ComparisonStage::ALL
        .iter()
        .map(|stage| (*stage, stage.kind()))
        .collect();
    assert_eq!(
        kinds,
        [
            (Capture, StageKind::Source),
            (Retrieval, StageKind::Filter),
            (Selection, StageKind::Filter),
            (ModelInput, StageKind::Filter),
            (FinalAction, StageKind::Filter),
        ]
    );
    assert_eq!(
        ComparisonStage::REACHABILITY,
        Reachability::DefaultProduction
    );
}

/// `docs/evaluator.md` is a test input: every `eval-compare-*` literal in it is one that a reader
/// accepts or the scoring writes, and each of them stands there.
#[test]
fn the_evaluator_document_names_the_schema_literals() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evaluator.md");
    let doc = std::fs::read_to_string(&path).expect("read docs/evaluator.md");
    let stated: BTreeSet<String> = doc
        .match_indices("`eval-compare-")
        .map(|(at, _)| doc[at + 1..].split('`').next().unwrap().to_string())
        .collect();
    let schemas = [
        serde_json::to_value(parse_comparison_manifest(MANIFEST).unwrap().schema),
        serde_json::to_value(parse_comparison_record(RECORD).unwrap().head.schema),
        serde_json::to_value(parse_comparison_labels(LABELS).unwrap().schema),
        serde_json::to_value(COMPARISON_SCORES_SCHEMA),
    ];
    let schemas = schemas.map(|literal| literal.unwrap().as_str().unwrap().to_string());
    let [manifest, record, labels, scores] = &schemas;
    let words = doc.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(words.contains(&format!("| `schema` | `{manifest}`. |")));
    assert!(words.contains(&format!("the head: `schema` (`{record}`)")));
    assert!(words.contains(&format!("| `schema` | `{labels}`. |")));
    assert!(words.contains(&format!("The output (`{scores}`)")));
    assert_eq!(stated, BTreeSet::from(schemas));
}
