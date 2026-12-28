//! The record form of a comparison run and its four scores of cost. The fixture under
//! `testdata/compare/run-invented/` is written by hand and every figure in it is invented; each
//! expected figure below is worked by hand in the test that uses it.

use std::collections::BTreeSet;

use eval_core::{
    CallOwner, CallsCost, CellDisagreement, CensorReason, ComparedModelCall, ComparedStages,
    ComparedToolCall, ComparisonFault, ComparisonRecord, ComparisonRefused, ComparisonRow,
    ComparisonStage, LatencySummary, Ledger, MemoryMeans, Observation, PercentileBound,
    Reachability, Required, Stage, StageKind, StageText, StageVerdict, StoreBytes, TokensCost,
    Upkeep, calls_cost, cell_agreement, latency_cost, parse_comparison_manifest,
    parse_comparison_record, tokens_cost, upkeep_cost,
};

const MANIFEST: &str = include_str!("../testdata/compare/run-invented/manifest.json");
const RECORD: &str = include_str!("../testdata/compare/run-invented/records.jsonl");

/// A row that used nothing; each test sets the members it scores.
fn row() -> ComparisonRow {
    let seen = || StageText::Text(String::new());
    ComparisonRow {
        task: "task".to_string(),
        prompt_digest: "0".repeat(64),
        answer: None,
        censored: None,
        elapsed_ms: 0,
        model_calls: Vec::new(),
        tool_calls: Vec::new(),
        stages: ComparedStages {
            capture: seen(),
            retrieval: seen(),
            selection: seen(),
            model_input: seen(),
            final_action: seen(),
        },
        upkeep: Upkeep::None,
    }
}

fn model_call(owner: CallOwner) -> ComparedModelCall {
    ComparedModelCall {
        owner,
        tokens_in: 1_000,
        cache_read: 9_000,
        cache_write: 500,
        tokens_out: 200,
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
    let latency = latency_cost(&rows);
    assert_eq!((latency.n, latency.censored), (4, 1));
    let percentiles: Vec<(u8, u64, PercentileBound)> = latency
        .percentiles
        .iter()
        .map(|percentile| (percentile.p, percentile.value, percentile.bound))
        .collect();
    // p50 is rank 2 of 4: 200, with two completions at or below it. p95 is rank 4 (3.8 rounded
    // up): 400, with three completions at or below it, so the fourth may lie anywhere above.
    assert_eq!(
        percentiles,
        [
            (50, 200, PercentileBound::Point),
            (95, 400, PercentileBound::Lower),
        ]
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

/// Rejects a count of every call row, which would give 5 model calls.
#[test]
fn the_products_own_calls_are_not_the_harnesss() {
    let tool = |name: &str| ComparedToolCall {
        name: name.to_string(),
        key: "0".repeat(64),
    };
    let rows = [
        ComparisonRow {
            model_calls: vec![
                model_call(CallOwner::Harness),
                model_call(CallOwner::Product),
                model_call(CallOwner::Harness),
            ],
            tool_calls: vec![tool("read")],
            ..row()
        },
        ComparisonRow {
            model_calls: vec![
                model_call(CallOwner::Harness),
                model_call(CallOwner::Product),
            ],
            tool_calls: vec![tool("read")],
            ..row()
        },
    ];
    assert_eq!(
        calls_cost(&rows),
        CallsCost {
            model_calls: 3,
            tool_calls: 2,
        }
    );
    assert_eq!(
        calls_cost(&[row()]),
        CallsCost {
            model_calls: 0,
            tool_calls: 0,
        }
    );
}

/// Rejects a count of the input alone (1,000), one that leaves out either cache figure (1,500 or
/// 10,000), and one that adds the product's call beside it (21,000 and 400).
#[test]
fn cached_tokens_are_tokens_in() {
    let rows = [ComparisonRow {
        model_calls: vec![
            model_call(CallOwner::Harness),
            model_call(CallOwner::Product),
        ],
        ..row()
    }];
    // 1,000 + 9,000 + 500 = 10,500.
    assert_eq!(
        tokens_cost(&rows),
        TokensCost {
            tokens_in: 10_500,
            tokens_out: 200,
        }
    );
    assert_eq!(
        tokens_cost(&[row()]),
        TokensCost {
            tokens_in: 0,
            tokens_out: 0,
        }
    );
}

/// Rejects a sum of the cumulative readings, 13,312 bytes and 320 ms, and a count of the last
/// row's product call alone.
#[test]
fn upkeep_is_the_last_reading_and_the_sum_of_the_products_calls() {
    let lived = |readings: Vec<Upkeep>| -> Vec<ComparisonRow> {
        readings
            .into_iter()
            .map(|upkeep| ComparisonRow { upkeep, ..row() })
            .collect()
    };
    assert_eq!(
        upkeep_cost(&lived(vec![index(5_120, 120, 1), index(8_192, 200, 1)])),
        Some(index(8_192, 200, 2))
    );
    assert_eq!(
        upkeep_cost(&lived(vec![
            Upkeep::Log { bytes: 700 },
            Upkeep::Log { bytes: 900 },
        ])),
        Some(Upkeep::Log { bytes: 900 })
    );
    assert_eq!(
        upkeep_cost(&lived(vec![Upkeep::None, Upkeep::None])),
        Some(Upkeep::None)
    );
    assert_eq!(upkeep_cost(&[]), None);
}

/// `text` with the first `from` on line `line` replaced.
fn planted(text: &str, line: usize, from: &str, to: &str) -> String {
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    assert!(lines[line].contains(from), "line {line} lacks {from}");
    lines[line] = lines[line].replacen(from, to, 1);
    lines.concat()
}

/// The fixture as another means of the same cell left it, with one planted difference.
fn other_means(line: usize, from: &str, to: &str) -> ComparisonRecord {
    let mut record = parse_comparison_record(&planted(RECORD, line, from, to)).unwrap();
    record.head.means = MemoryMeans::Keyed;
    record
}

/// Rejects a comparison that reads fewer than the five inputs, one that names another input, and
/// one that compares the first task's prompt alone.
#[test]
fn records_of_one_cell_that_differ_in_a_fixed_input_are_refused_by_its_name() {
    let fixture = parse_comparison_record(RECORD).unwrap();
    let agreement = |other: ComparisonRecord| cell_agreement(&[fixture.clone(), other]);
    let differs = |member| Err(CellDisagreement::Head { member });
    for (input, from, to) in [
        ("time", "\"digest\":\"a1", "\"digest\":\"ff"),
        ("permissions", "\"digest\":\"b2", "\"digest\":\"ff"),
        ("evidence", "\"digest\":\"c3", "\"digest\":\"ff"),
        ("model", "\"digest\":\"d4", "\"digest\":\"ff"),
        ("budget", "\"max_tool_calls\":8", "\"max_tool_calls\":9"),
    ] {
        assert_eq!(agreement(other_means(0, from, to)), differs(input));
        let nameless = planted(
            RECORD,
            0,
            &format!("\"{input}\":{{"),
            &format!("\"{input}_was\":{{"),
        );
        assert!(
            parse_comparison_record(&nameless).is_err(),
            "a head without {input}"
        );
    }
    assert_eq!(
        agreement(other_means(
            0,
            "\"context_window_tokens\":32000",
            "\"context_window_tokens\":32001"
        )),
        differs("budget")
    );

    let prompt = |task: &str| {
        Err(CellDisagreement::Prompt {
            task: task.to_string(),
        })
    };
    let other_words = other_means(3, "\"prompt_digest\":\"03", "\"prompt_digest\":\"ff");
    assert_eq!(agreement(other_words), prompt("task-3"));
    let mut one_task_short = fixture.clone();
    one_task_short.rows.pop();
    assert_eq!(agreement(one_task_short.clone()), prompt("task-4"));
    assert_eq!(
        cell_agreement(&[one_task_short, fixture.clone()]),
        prompt("task-4")
    );

    // The controls: the same inputs under another means agree, and so does a digest whose value
    // one record leaves out; a record of another cell is refused.
    let same = || other_means(0, "eidnara", "keyed");
    assert_eq!(agreement(same()), Ok(()));
    let without_value = other_means(0, ",\"value\":\"invented-model\"", "");
    assert_eq!(agreement(without_value.clone()), Ok(()));
    let aged = other_means(0, "\"age\":\"fresh\"", "\"age\":\"aged\"");
    assert_eq!(
        cell_agreement(&[fixture.clone(), same(), without_value, aged]),
        differs("age")
    );
}

fn refusal(row: usize, member: &str, fault: ComparisonFault) -> ComparisonRefused {
    ComparisonRefused {
        row,
        member: Some(member.to_string()),
        fault,
    }
}

/// Rejects a reader that skips a member it does not know, one that reads an absent `censored` as
/// a completed task, one that names the wrong member, and one that repeats what it refused.
#[test]
fn the_form_round_trips_and_a_refusal_names_the_row_and_member_and_no_value() {
    let manifest = parse_comparison_manifest(MANIFEST).unwrap();
    assert_eq!(
        serde_json::to_string_pretty(&manifest).unwrap() + "\n",
        MANIFEST
    );
    assert_eq!(manifest.kind, None);
    let record = parse_comparison_record(RECORD).unwrap();
    let mut written = serde_json::to_string(&record.head).unwrap() + "\n";
    for row in &record.rows {
        written += &(serde_json::to_string(row).unwrap() + "\n");
    }
    assert_eq!(written, RECORD);

    use ComparisonFault::{MissingMember, UnknownMember, Value};
    let refuse_manifest = |from: &str, to: &str, member: &str, fault| {
        let line = MANIFEST.lines().position(|line| line.contains(from));
        let text = planted(MANIFEST, line.unwrap(), from, to);
        let refused = parse_comparison_manifest(&text).unwrap_err();
        assert!(!format!("{refused}").contains("PLANTED"), "{refused}");
        assert_eq!(refused, refusal(0, member, fault));
    };
    let extra = "\"note\": \"PLANTED\", ";
    refuse_manifest(
        "\"host_revision\"",
        &format!("{extra}\"host_revision\""),
        "note",
        UnknownMember,
    );
    refuse_manifest("whole_word", "PLANTED", "rule", Value);
    refuse_manifest(
        "\"an invented run has no build\"",
        "[\"PLANTED\"]",
        "build",
        Value,
    );

    let call = "\"owner\":\"product\"";
    let with_extra = format!("{extra}{call}");
    for (row, from, to, member, fault) in [
        (
            0,
            "\"harness\":",
            "\"note\":\"PLANTED\",\"harness\":",
            "note",
            UnknownMember,
        ),
        (0, "eval-compare-record/v1", "PLANTED", "schema", Value),
        (0, "\"tasks\":4", "\"tasks\":5", "tasks", Value),
        (
            2,
            "\"answer\":",
            "\"note\":\"PLANTED\",\"answer\":",
            "note",
            UnknownMember,
        ),
        (1, call, &with_extra, "note", UnknownMember),
        (
            3,
            "\"censored\":\"hard_deadline_ms\",",
            "",
            "censored",
            MissingMember,
        ),
        (3, "\"hard_deadline_ms\"", "\"PLANTED\"", "censored", Value),
        (
            2,
            "\"elapsed_ms\":240",
            "\"elapsed_ms\":\"PLANTED\"",
            "elapsed_ms",
            Value,
        ),
        (
            4,
            "\"prompt_digest\":\"04",
            "\"prompt_digest\":\"PLANTED",
            "prompt_digest",
            Value,
        ),
        // The members around these hold quotes, braces and nested members of other names.
        (
            2,
            "\"processor_ms\":15",
            "\"processor_ms\":\"PLANTED\"",
            "processor_ms",
            Value,
        ),
        (
            2,
            "}],\"tool_calls\"",
            "},\"PLANTED\"],\"tool_calls\"",
            "model_calls",
            Value,
        ),
        (3, "task-3", "task-2", "task", Value),
    ] {
        let refused = parse_comparison_record(&planted(RECORD, row, from, to)).unwrap_err();
        assert!(!format!("{refused}").contains("PLANTED"), "{refused}");
        assert_eq!(refused, refusal(row, member, fault));
    }

    let nameless = |row, fault| {
        Err(ComparisonRefused {
            row,
            member: None,
            fault,
        })
    };
    let three_rows: String = RECORD.split_inclusive('\n').take(4).collect();
    assert_eq!(
        parse_comparison_record(&three_rows),
        Err(refusal(0, "tasks", Value))
    );
    let cut = &RECORD[..RECORD.len() - 10];
    assert_eq!(
        parse_comparison_record(cut),
        nameless(4, ComparisonFault::NotJson)
    );
    assert_eq!(
        parse_comparison_record(""),
        nameless(0, ComparisonFault::NotJson)
    );

    // 4 MiB is 4,194,304 bytes; a line of that length is read and one byte more is refused.
    let answer = "\"answer\":\"";
    let padded = |length: usize| {
        let padding = "x".repeat(length - RECORD.lines().nth(2).unwrap().len());
        planted(RECORD, 2, answer, &(answer.to_string() + &padding))
    };
    assert!(parse_comparison_record(&padded(4_194_304)).is_ok());
    assert_eq!(
        parse_comparison_record(&padded(4_194_305)),
        nameless(2, ComparisonFault::LineOverBound)
    );
}

/// Rejects a list in another order and a later stage read as a second source: either moves the
/// loss of a value that capture and retrieval held and selection dropped.
#[test]
fn the_five_stages_place_a_value_lost_at_selection() {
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
    let mut ledger = Ledger::default();
    for (stage, held) in [
        (Capture, true),
        (Retrieval, true),
        (Selection, false),
        (ModelInput, false),
        (FinalAction, false),
    ] {
        let sighted = held.then(|| "value".to_string()).into_iter().collect();
        ledger.observe(Observation::new(stage, 0, None, sighted).unwrap());
    }
    let required = [Required {
        occurrence: "value".to_string(),
        entry: Capture,
    }];
    assert_eq!(
        ledger.verdict(&required, &BTreeSet::new(), FinalAction),
        StageVerdict::FirstLoss(Selection)
    );
}

/// `docs/evaluator.md` is a test input: every `eval-compare-*` literal in it is one that the
/// readers accept, and each of the two stands there.
#[test]
fn the_evaluator_document_names_the_two_schema_literals() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evaluator.md");
    let doc = std::fs::read_to_string(&path).expect("read docs/evaluator.md");
    let stated: BTreeSet<String> = doc
        .match_indices("`eval-compare-")
        .map(|(at, _)| doc[at + 1..].split('`').next().unwrap().to_string())
        .collect();
    let accepted = [
        serde_json::to_value(parse_comparison_manifest(MANIFEST).unwrap().schema).unwrap(),
        serde_json::to_value(parse_comparison_record(RECORD).unwrap().head.schema).unwrap(),
    ];
    assert_eq!(
        stated,
        accepted
            .iter()
            .map(|literal| literal.as_str().unwrap().to_string())
            .collect()
    );
}
