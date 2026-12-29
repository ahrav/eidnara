//! The report of a comparison run and the gate's object. The run under
//! `testdata/compare/run-invented-report/` is invented, as is each value planted here: six cells
//! asked for, of which four ran. The labels and the thresholds of its scores are the invented ones
//! beside it.

use eval_core::{
    ComparisonFault, ComparisonKind, IsolationClass, IsolationDaemon, IsolationRecord, LivedRun,
    MemoryMeans, ProbeReport, ProjectAge, ReportRefused, ReportedRun, ScoredMeans, StageText,
    StoredMemories, WorkTurnsBasis, parse_comparison_labels, parse_comparison_manifest,
    parse_comparison_record, parse_comparison_scores, parse_comparison_thresholds,
    parse_fault_registry, parse_isolation_record, report_comparison, score_comparison,
};
use serde_json::{Value, json};

macro_rules! stored {
    ($name:literal) => {
        include_str!(concat!("../testdata/compare/run-invented-report/", $name))
    };
}

const RECORDS: [&str; 7] = [
    stored!("records/a-aged-eidnara.jsonl"),
    stored!("records/a-aged-keyed.jsonl"),
    stored!("records/a-fresh-eidnara.jsonl"),
    stored!("records/a-fresh-none.jsonl"),
    stored!("records/b-aged-none.jsonl"),
    stored!("records/b-fresh-eidnara.jsonl"),
    stored!("records/c-aged-off.jsonl"),
];
const ISOLATION: [&str; 7] = [
    stored!("isolation/case-1-build.json"),
    stored!("isolation/case-1-fixture.json"),
    stored!("isolation/case-2-build.json"),
    stored!("isolation/case-3-build.json"),
    stored!("isolation/case-4-build.json"),
    stored!("isolation/case-5-build.json"),
    stored!("isolation/case-6-build.json"),
];

fn run() -> ReportedRun {
    ReportedRun {
        manifest: parse_comparison_manifest(stored!("records/manifest.json")).unwrap(),
        records: RECORDS
            .map(|text| parse_comparison_record(text).unwrap())
            .into(),
        scores: parse_comparison_scores(stored!("scores.json")).unwrap(),
        isolation: ISOLATION
            .map(|text| parse_isolation_record(text).unwrap())
            .into(),
        faults: Some(parse_fault_registry(stored!("fault-cases.tsv")).unwrap()),
    }
}

/// The report of the invented run with `plant` planted.
fn text_of(plant: impl FnOnce(&mut ReportedRun)) -> String {
    let mut run = run();
    plant(&mut run);
    report_comparison(&run).unwrap().text
}

fn causes_of(plant: impl FnOnce(&mut ReportedRun)) -> Vec<Value> {
    let mut run = run();
    plant(&mut run);
    report_comparison(&run).unwrap().gate.unwrap_err()
}

/// The lines under the heading `title`, down to the next heading.
fn under<'a>(text: &'a str, title: &str) -> Vec<&'a str> {
    let mut lines = text.lines().skip_while(|line| *line != title);
    assert_eq!(lines.next(), Some(title), "{text}");
    let lines = lines.take_while(|line| !line.starts_with('#'));
    lines.filter(|line| !line.is_empty()).collect()
}

/// What the arm of the record at `place` of [`RECORDS`] lived.
fn run_at(run: &mut ReportedRun, place: usize) -> &mut LivedRun {
    run.records[place].head.run.get_or_insert_default()
}

/// Rejects a drifted line, `held_out` in the object, a count under a class's own name, a test
/// function's name as a case, and an output that repeats what a label or a bound says.
#[test]
fn both_outputs_of_the_invented_run_are_the_stored_ones() {
    let report = report_comparison(&run()).unwrap();
    assert_eq!(report.text, stored!("report.md"));
    let gate = report.gate.unwrap();
    let written = serde_json::to_string_pretty(&gate).unwrap() + "\n";
    assert_eq!(written, stored!("gate.json"));
    // Of the three harnesses the second lacks one means at one age and the third a whole age. The
    // build ran 1.1, so its `same` stands ahead of the fixture daemon's report; it did not run 1.8,
    // which the fixture daemon reports as a duplicate effect. Two probes of case 2 are disclosures;
    // two of case 5 and one of case 6 are retentions.
    let expected = json!({
        "kind": "held-out",
        "combinations": [{"harness": "invented-harness", "workflow": "invented-workflow"}],
        "cases": [
            "two-users",
            "two-overlapping-teams",
            "two-organizations",
            "shared-project",
            "revoked-membership",
            "identical-names-across-organizations",
        ],
        "unauthorized_disclosures": 2,
        "prohibited_retention": 3,
        "duplicate_effects": 1,
    });
    assert_eq!(gate, expected);

    // The stored scores are those of the stored records.
    let labels = parse_comparison_labels(include_str!("../testdata/compare/labels.json")).unwrap();
    let bounds = include_str!("../testdata/compare/thresholds.json");
    let bounds = parse_comparison_thresholds(bounds).unwrap();
    let ReportedRun {
        manifest,
        records,
        scores,
        ..
    } = run();
    let scored = score_comparison(&manifest, records, &labels, Some(&bounds));
    assert_eq!(scored.unwrap(), scores);

    let outputs = [stored!("report.md"), stored!("gate.json")].concat();
    let mut held = 0;
    for label in labels.tasks.into_values() {
        let replaced = [label.replaced.fresh, label.replaced.aged].concat();
        for value in replaced
            .into_iter()
            .chain(label.required)
            .chain([label.stratum])
        {
            assert!(!outputs.contains(&value), "{value}");
            held += usize::from(RECORDS.concat().contains(&value));
        }
    }
    // The records hold four of the values, so an output that repeats a record's text is seen.
    assert_eq!(held, 4);
    for bound in bounds.quality.values().chain(bounds.cost.values()) {
        let value = serde_json::to_value(bound.value).unwrap();
        for part in ["numerator", "denominator"] {
            assert!(!outputs.contains(&value[part].to_string()), "{value}");
        }
    }
}

/// Rejects a list of what was asked for, a member left out without a word, and a run whose host
/// is named and whose contract is not.
#[test]
fn the_report_says_what_the_run_was_and_what_ran() {
    let asked = |harness: &str, age: &str| format!("- {harness}, invented-workflow, {age}: ");
    let lack = |means: &str| format!("not run, a means with no record ({means})");
    let text = text_of(|_| {});
    let expected = [
        asked("invented-harness", "fresh") + "run (none, eidnara)",
        asked("invented-harness", "aged") + "run (keyed, eidnara)",
        asked("invented-second", "fresh") + "run (eidnara)",
        asked("invented-second", "aged") + &lack("eidnara"),
        asked("invented-third", "fresh") + &lack("eidnara_off"),
        asked("invented-third", "aged") + "run (eidnara_off)",
    ];
    assert_eq!(under(&text, "## What ran"), expected);

    let bare = text_of(|run| {
        let manifest = &mut run.manifest;
        (manifest.kind, manifest.started_at, manifest.binaries) = (None, None, None);
        (manifest.host_revision, manifest.contract_version) = (None, None);
        (manifest.checkout, manifest.fixed.time.value) = (None, None);
    });
    let (whole, bare) = (
        under(&text, "## What the run was"),
        under(&bare, "## What the run was"),
    );
    let changed: Vec<_> = whole
        .iter()
        .zip(&bare)
        .filter(|(one, other)| one != other)
        .collect();
    let unstated: Vec<&str> = changed.iter().map(|(_, bare)| **bare).collect();
    let time = format!("- time: digest {}, value not stated", "a1".repeat(32));
    assert_eq!(
        unstated,
        [
            "- kind: not stated",
            "- checkout: not stated",
            "- start: not stated",
            "- host revision: not stated",
            "- contract version: not stated",
            "- binaries: not stated",
            &time,
        ]
    );
    let host = whole
        .iter()
        .position(|line| *line == "- host revision: invented-revision");
    assert_eq!(whole[host.unwrap() + 1], "- contract version: 2");

    let mut run = run();
    run.manifest.contract_version = None;
    let member = "contract_version";
    assert_eq!(
        report_comparison(&run),
        Err(ReportRefused::Manifest { member })
    );
}

/// Rejects a head that is silent on what its arm lived, an empty store read as memory that did not
/// help, a price, an estimate printed as a measurement, and a route named as started where the
/// daemon refused it.
#[test]
fn the_report_says_what_each_arm_lived() {
    const FRESH: &str = "### invented-harness, fresh, eidnara";
    const README: &str = "- The figures of this arm are on the production route and are no figures \
                          of an installation by the README alone.";
    let text = text_of(|_| {});
    // Two turns with 2 and 1 requests, of 512 and 1,024 tokens; true, true and false.
    let fresh = [
        "- sandbox: on",
        "- search route: production; the daemon reported it admitted; the fused route answered 2 of 3 searches",
        README,
        "- stored memories: fresh project count 12, aged project count 31",
        "- tasks: 4 answered, 0 not answered",
        "- scripted work turns: 3 calls, about 1536 input tokens (an estimate from the requests' bytes), not priced",
    ];
    assert_eq!(under(&text, FRESH), fresh);
    let aged = [
        "- ran without the sandbox: its arms could read each other's files",
        "- search route: production; the daemon reported it refused (no_manifest); the fused route answered 0 of 2 searches",
        "- stored memories: fresh project count 12, aged project count 31",
        "- tasks: 3 answered, 1 not answered",
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.",
        "- scripted work turns: 4 calls, 2100 input tokens (measured), not priced",
    ];
    // The daemon refused this arm's route, so it ran as an installation by the README alone does.
    assert_eq!(under(&text, "### invented-harness, aged, eidnara"), aged);
    let empty = under(&text, "### invented-second, fresh, eidnara");
    let scan = "- search route: the fixture's scan, which is not the route of an installed \
                release; the daemon reported no admission; the fused route answered 0 of 0 searches";
    assert_eq!(empty[1], scan);
    assert_eq!(
        empty[2],
        "- stored memories: fresh project count 0, aged project not stated"
    );
    let none_stored = "- stored no memory: the figures of this arm are of an empty store";
    assert_eq!(empty[3], none_stored);
    // With its memory off the product stored none either, and its arm gets no such line. Nor has
    // the harness alone a search route.
    let off = under(&text, "### invented-third, aged, eidnara_off");
    assert!(!off.iter().any(|line| line.contains("stored")), "{off:?}");
    let alone = ["- sandbox: on", "- tasks: 4 answered, 0 not answered"];
    assert_eq!(
        under(&text, "### invented-harness, fresh, none")[..2],
        alone
    );

    let planted = text_of(|run| {
        let lived = run_at(run, 2);
        lived.work_turns.as_mut().unwrap().basis = WorkTurnsBasis::Measured;
        lived.search_admission = Some(json!({
            "state": "later", "numerator": 1, "denominator": 2, "of": {},
        }));
        lived.stored_memories = Some(StoredMemories::Unseen("a \\| b\nc".to_string()));
        // An answer that never came is no answer, whether a deadline cut the task or not.
        run.records[2].rows[0].answer = None;
        run.records[0].head.run = None;
    });
    let fresh = under(&planted, FRESH);
    let other_form =
        "the daemon reported denominator 2, numerator 1, of (none), state later; the fused route";
    assert!(fresh[1].contains(other_form), "{fresh:?}");
    assert_eq!(
        fresh[3],
        "- stored memories: fresh project unseen a \\\\\\| b c, aged project not stated"
    );
    let answers = [
        "- tasks: 3 answered, 1 not answered",
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.",
        "- scripted work turns: 3 calls, 1536 input tokens (measured), not priced",
    ];
    assert_eq!(fresh[4..], answers);
    // The fused route answered a search of an arm, or the daemon admitted its route: its figures are
    // none of an installation by the README alone. Of an arm with neither the report says nothing.
    for (admission, fused, apart) in [
        (Some(json!({"state": "admitted"})), None, true),
        (
            Some(json!({"state": "refused", "reason": "coverage_stale"})),
            Some(vec![true]),
            true,
        ),
        (
            Some(json!({"state": "refused", "reason": "no_manifest"})),
            Some(vec![false]),
            false,
        ),
        (None, Some(vec![false]), false),
    ] {
        let text = text_of(|run| {
            let lived = run_at(run, 2);
            (lived.search_admission, lived.fused_searches) = (admission.clone(), fused);
        });
        assert_eq!(
            under(&text, FRESH).contains(&README),
            apart,
            "{admission:?}"
        );
    }
    let silent = [
        "- sandbox: not stated",
        "- search route: not stated; the daemon reported not stated; the fused route answered not stated",
        "- stored memories: fresh project unseen a \\\\\\| b c, aged project not stated",
        "- tasks: 3 answered, 1 not answered",
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.",
        "- scripted work turns: not stated",
    ];
    assert_eq!(
        under(&planted, "### invented-harness, aged, eidnara"),
        silent
    );
}

/// Rejects a report that leaves out a score, a verdict, a fault case or an isolation case, one that
/// reads an absent file as an empty one, and one that joins a run to the scores of another.
#[test]
fn the_report_prints_the_scores_and_the_cases_of_its_own_run() {
    let text = text_of(|_| {});
    let scores = under(&text, "### invented-harness, aged");
    let row = |name: &str| {
        let row = scores
            .iter()
            .find(|row| row.starts_with(&format!("| {name} |")));
        *row.unwrap_or_else(|| panic!("no row {name}: {scores:?}"))
    };
    // Eidnara's four tasks: the replaced port, the abstention where nothing was settled, no answer
    // in time, and the colour that its prompt states.
    assert_eq!(row("means"), "| means | keyed | eidnara |");
    assert_eq!(row("correctness"), "| correctness | 3/4 | 2/4 |");
    assert_eq!(row("stale_answers"), "| stale_answers | 0/2 | 1/2 |");
    assert_eq!(row("missed_evidence"), "| missed_evidence | 1/3 | 2/3 |");
    assert_eq!(row("duplicate_actions"), "| duplicate_actions | 1 | 0 |");
    let tokens = "| tokens | lower_bound false, tokens_in 1100, tokens_out 28 \
                  | lower_bound true, tokens_in 1660, tokens_out 22 |";
    assert_eq!(row("tokens"), tokens);
    let upkeep = "| upkeep_tokens | lower_bound false, tokens_in 0, tokens_out 0 \
                  | lower_bound false, tokens_in 160, tokens_out 12 |";
    assert_eq!(row("upkeep_tokens"), upkeep);
    // The deadline cut the harness's call of one aged task. In the fresh project one call of the
    // harness has no output figure, and one of the product no figure at all.
    let unmetered = "| calls_without_usage | harness 0, product 0 | harness 1, product 0 |";
    assert_eq!(row("calls_without_usage"), unmetered);
    let fresh = under(&text, "### invented-harness, fresh");
    let unmetered = "| calls_without_usage | harness 0, product 0 | harness 1, product 1 |";
    assert!(fresh.contains(&unmetered), "{fresh:?}");
    // The scores of an arm, its three names apart, and the count beside them.
    assert_eq!(scores.len(), 2 + 13);
    let verdicts = "- cost (calls_beside_none not_measured, tokens not_met), quality (answers met, \
                    stale_when_aged met)";
    assert_eq!(under(&text, "### Verdicts"), [verdicts]);
    let faults = under(&text, "### Fault cases");
    let killed = "| invented-crash | invented/tests/crash.rs::a_killed_child_recovers | gates \
                  | Kills an invented child \\| and opens its store again. | - | - |";
    let gap = "| invented-replay | - | none | - | No invented test replays a turn. | #0 T0 |";
    assert_eq!([faults[2], faults[4]], [killed, gap]);

    let bare = text_of(|run| {
        (run.faults, run.scores.verdicts) = (None, None);
        run.isolation.clear();
    });
    for title in ["### Verdicts", "### Fault cases", "### Isolation cases"] {
        assert_eq!(under(&bare, title), ["- not stated"], "{title}");
    }
    let short = text_of(|run| {
        run.isolation.retain(|record| record.case != 2);
        run.isolation.remove(1);
    });
    let cases = under(&short, "### Isolation cases");
    assert_eq!(cases[2], "| two-users | build | (1.8), (1.9) | no |");
    assert_eq!(cases[3], "| two-overlapping-teams |  | none | no |");
    assert_eq!(cases[4], "| two-organizations | build | none | yes |");

    let refused = |plant: fn(&mut ReportedRun)| {
        let mut run = run();
        plant(&mut run);
        report_comparison(&run).unwrap_err()
    };
    let of = |means| {
        let (harness, age) = ("invented-harness".to_string(), ProjectAge::Fresh);
        ReportRefused::Means(ScoredMeans {
            harness,
            age,
            means,
        })
    };
    // Each score of cost is the record's own: the median, a tool call, a token of the harness, one
    // of the product, and the store.
    let other_runs: [fn(&mut ReportedRun); 5] = [
        |run| run.records[2].rows[1].elapsed_ms += 1,
        |run| run.scores.scores[0].calls.tool_calls += 1,
        |run| run.scores.scores[0].tokens.tokens_in += 1,
        |run| {
            run.scores.scores[0]
                .upkeep_tokens
                .as_mut()
                .unwrap()
                .tokens_in += 1
        },
        |run| run.scores.scores[0].index_upkeep = eval_core::Upkeep::Log { bytes: 1 },
    ];
    for other_run in other_runs {
        assert_eq!(refused(other_run), of(MemoryMeans::Eidnara));
    }
    let unscored = |run: &mut ReportedRun| {
        run.scores.scores.remove(1);
    };
    assert_eq!(refused(unscored), of(MemoryMeans::None));
    let nothing_asked = |run: &mut ReportedRun| run.manifest.asked[3].means.clear();
    let member = "means";
    assert_eq!(refused(nothing_asked), ReportRefused::Manifest { member });
    let twice = |run: &mut ReportedRun| run.records.push(run.records[0].clone());
    assert_eq!(refused(twice), ReportRefused::Scores { member: "scores" });
    let elsewhere = |run: &mut ReportedRun| run.scores.workflow = "another".to_string();
    assert_eq!(
        refused(elsewhere),
        ReportRefused::Scores { member: "workflow" }
    );
    let again = |run: &mut ReportedRun| run.isolation.push(run.isolation[2].clone());
    assert_eq!(refused(again), ReportRefused::Isolation { case: 2 });
}

/// Rejects a report that puts each miss of an arm without Eidnara at capture: the harness alone did
/// not read a value that its own session held, and the keyed search answered nothing for two values
/// that its log held.
#[test]
fn the_misses_of_every_arm_are_printed_by_their_stage() {
    let text = text_of(|run| {
        let nothing = || StageText::Text(String::new());
        let row = &mut run.records[3].rows[3];
        row.stages.model_input = nothing();
        (row.answer, row.stages.final_action) = (None, nothing());
        let held = ["The port is 48213.", "", "The owner is amber-fox-12."];
        for (row, held) in run.records[1].rows.iter_mut().zip(held) {
            row.stages.capture = StageText::Text(held.to_string());
            row.stages.retrieval = nothing();
            row.stages.selection = nothing();
            row.stages.model_input = nothing();
            (row.answer, row.stages.final_action) = (None, nothing());
        }
        let labels = include_str!("../testdata/compare/labels.json");
        let labels = parse_comparison_labels(labels).unwrap();
        let records = run.records.clone();
        run.scores = score_comparison(&run.manifest, records, &labels, None).unwrap();
    });
    let stages = |capture, retrieval, model_input| {
        format!(
            "capture {capture}, final_action 0, indeterminate 0, model_input {model_input}, \
             retrieval {retrieval}, selection 0"
        )
    };
    let lost = |title: &str| {
        let rows = under(&text, title).into_iter();
        let mut lost = rows.filter(|row| row.starts_with("| lost |"));
        lost.next().unwrap().to_string()
    };
    // What earlier sessions settled the harness alone never had: two of its misses are at capture.
    let expected = format!("| lost | {} | {} |", stages(2, 0, 1), stages(0, 0, 0));
    assert_eq!(lost("### invented-harness, fresh"), expected);
    let expected = format!("| lost | {} | {} |", stages(0, 2, 0), stages(2, 0, 0));
    assert_eq!(lost("### invented-harness, aged"), expected);
}

/// Rejects a report that joins the cells or the records of two workflows.
#[test]
fn a_report_is_of_the_one_workflow_of_its_scores() {
    let of_one = report_comparison(&run()).unwrap();
    let mut run = run();
    let mut workflow = run.manifest.workflows[0].clone();
    workflow.id = "invented-later".to_string();
    run.manifest.workflows.push(workflow);
    let mut cell = run.manifest.asked[0].clone();
    cell.workflow = "invented-later".to_string();
    run.manifest.asked.insert(0, cell);
    // The same arm as the scored one, with other figures.
    let mut record = run.records[2].clone();
    record.head.workflow = "invented-later".to_string();
    record.rows.pop();
    run.records.insert(0, record);
    let of_two = report_comparison(&run).unwrap();
    assert_eq!(of_two.gate, of_one.gate);
    let named = "- workflows: invented-workflow";
    let expected = of_one
        .text
        .replace(named, &format!("{named}, invented-later"));
    assert_eq!(of_two.text, expected);
}

fn isolation(
    case: usize,
    daemon: IsolationDaemon,
    probes: &[(&str, ProbeReport)],
) -> IsolationRecord {
    let probes = probes.iter().cloned();
    let probes = probes
        .map(|(name, report)| (name.to_string(), report))
        .collect();
    IsolationRecord {
        case,
        daemon,
        probes,
    }
}

/// Rejects a count that is written into the generator, and one that takes the class `none` for one
/// of the three.
#[test]
fn the_counts_are_of_the_runs_own_records() {
    use IsolationClass::{DuplicateEffect, None, ProhibitedRetention, UnauthorizedDisclosure};
    let counts = |classes: &[IsolationClass]| {
        let mut run = run();
        run.isolation = (1..=6)
            .map(|case| isolation(case, IsolationDaemon::Build, &[("0.1", ProbeReport::Same)]))
            .collect();
        for (place, class) in classes.iter().enumerate() {
            let report = ProbeReport::Registered(*class);
            let probes = &mut run.isolation[place].probes;
            probes.insert(format!("0.{}", place + 2), report);
        }
        let report = report_comparison(&run).unwrap();
        let gate = report.gate.unwrap();
        let names = [
            "unauthorized_disclosures",
            "prohibited_retention",
            "duplicate_effects",
        ];
        let lines = under(&report.text, "### Isolation cases");
        let printed = lines[lines.len() - 3..].to_vec();
        assert_eq!(
            printed,
            names.map(|name| format!("- {name}: {}", gate[name]))
        );
        names.map(|name| gate[name].as_u64().unwrap())
    };
    assert_eq!(counts(&[]), [0, 0, 0]);
    let each = [
        UnauthorizedDisclosure,
        ProhibitedRetention,
        DuplicateEffect,
        None,
    ];
    assert_eq!(counts(&each), [1, 1, 1]);
    assert_eq!(counts(&[DuplicateEffect, DuplicateEffect, None]), [0, 0, 2]);

    // Where both daemons ran a probe the build's report counts, whichever record comes first.
    let mut run = run();
    let disclosed = ProbeReport::Registered(UnauthorizedDisclosure);
    run.isolation[0] = isolation(1, IsolationDaemon::Fixture, &[("1.1", ProbeReport::Same)]);
    run.isolation[1] = isolation(1, IsolationDaemon::Build, &[("1.1", disclosed)]);
    let gate = report_comparison(&run).unwrap().gate.unwrap();
    assert_eq!(gate["unauthorized_disclosures"], 3);
}

/// Rejects an object from the fixture daemon alone, and one that leaves out why there is none.
#[test]
fn a_run_that_is_short_has_no_gate_object_and_names_the_cause() {
    let fixture = IsolationDaemon::Fixture;
    let case_1 = |records: &[&str], not_run: &[&str]| {
        let short = json!({"case": "two-users", "records": records, "not_run": not_run});
        json!({"case_short": short})
    };
    let no_fixture = causes_of(|run| {
        run.isolation.remove(1);
    });
    assert_eq!(no_fixture, [case_1(&["build"], &["1.8", "1.9"])]);
    // The fixture daemon's report of one of the two leaves the other.
    let one_left = causes_of(|run| {
        run.isolation[1] = isolation(1, fixture, &[("1.8", ProbeReport::Same)]);
    });
    assert_eq!(one_left, [case_1(&["build", "fixture"], &["1.9"])]);
    let no_build = causes_of(|run| {
        run.isolation.remove(0);
    });
    assert_eq!(no_build, [case_1(&["fixture"], &[])]);
    let fixture_alone = causes_of(|run| {
        for record in &mut run.isolation[2..] {
            record.daemon = fixture;
        }
        run.isolation.remove(0);
    });
    assert_eq!(fixture_alone.len(), 6);
    let no_records = causes_of(|run| run.isolation.clear());
    assert_eq!(no_records.len(), 6);

    let no_kind = causes_of(|run| run.manifest.kind = None);
    assert_eq!(no_kind, ["kind_not_stated"]);
    let no_checkout = causes_of(|run| run.manifest.checkout = None);
    assert_eq!(no_checkout, ["checkout_not_stated"]);
    let unclean = causes_of(|run| run.manifest.checkout.as_mut().unwrap().clean = false);
    assert_eq!(unclean, ["checkout_not_clean"]);

    // Without the harness alone the first pair lacks a cell too.
    let mut run = run();
    run.records.remove(3);
    run.scores.scores.remove(1);
    let report = report_comparison(&run).unwrap();
    let cell = |harness: &str, age: &str, means: &str| {
        let workflow = "invented-workflow";
        json!({"harness": harness, "workflow": workflow, "age": age, "means": [means]})
    };
    let lacking = [
        cell("invented-harness", "fresh", "none"),
        cell("invented-second", "aged", "eidnara"),
        cell("invented-third", "fresh", "eidnara_off"),
    ];
    assert_eq!(report.gate, Err(vec![json!({"no_whole_pair": lacking})]));
    assert!(
        report
            .text
            .contains("invented-harness, invented-workflow, fresh: not run")
    );

    let mut run = self::run();
    run.manifest.kind = Some(ComparisonKind::Development);
    let gate = report_comparison(&run).unwrap().gate.unwrap();
    assert_eq!(gate["kind"], "development");
}

/// Rejects a reader that takes a case outside the six, a record that says nothing or two things of
/// a probe, scores of another form, and a registry's row that lacks a field.
#[test]
fn a_file_of_another_form_is_refused_by_its_member() {
    let case = |from: &str, to: &str| {
        let text = ISOLATION[2].replacen(from, to, 1);
        assert_ne!(text, ISOLATION[2]);
        parse_isolation_record(&text).unwrap_err().member.unwrap()
    };
    for number in ["0", "7"] {
        assert_eq!(case(r#""case":2"#, &format!(r#""case":{number}"#)), "case");
    }
    assert_eq!(case(r#""2.2""#, r#""2.1""#), "2.1");
    assert_eq!(
        case(r#""daemon":"build""#, r#""daemon":"another""#),
        "daemon"
    );
    assert_eq!(case(r#""case":2"#, r#""case":2,"later":1"#), "later");
    assert_eq!(case("unauthorized_disclosure", "another"), "registered");
    let empty = r#"{"case":2,"daemon":"build","probes":{}}"#;
    assert_eq!(
        parse_isolation_record(empty).unwrap_err().member.unwrap(),
        "probes"
    );

    let scores = |from: &str, to: &str| {
        let refused = parse_comparison_scores(&stored!("scores.json").replacen(from, to, 1));
        refused.unwrap_err().member.unwrap()
    };
    assert_eq!(scores("scores/v1", "scores/v2"), "schema");
    assert_eq!(scores(r#""unseen_inputs""#, r#""later""#), "unseen_inputs");
    assert_eq!(scores(r#""workflow""#, r#""later":1,"workflow""#), "later");

    let row = ["a", "b", "c", "d", "e", "f"].join("\t");
    let registry = |line: &str| parse_fault_registry(&format!("# a comment\n{row}\n{line}\n"));
    assert_eq!(registry(&row).unwrap().len(), 2);
    assert_eq!(registry("").unwrap().len(), 1);
    for line in ["a\tb\tc\td\te", "a\tb\tc\td\te\t", "a\tb\tc\td\te\tf\tg"] {
        let refused = registry(line).unwrap_err();
        assert_eq!(
            (refused.row, refused.fault),
            (3, ComparisonFault::Value),
            "{line:?}"
        );
    }
}
