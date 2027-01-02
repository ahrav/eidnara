//! The report of a comparison run and the gate's object. The run under
//! `testdata/compare/run-invented-report/` is invented, as is each value planted here: six cells
//! asked for, of which four lack no record. The labels and the thresholds of its scores are the
//! invented ones beside it.

use eval_core::{
    CallOwner, CellDisagreement, CensorReason, ComparisonFault, ComparisonKind, ComparisonRecord,
    ComparisonRow, IsolationClass, IsolationDaemon, IsolationRecord, IsolationRuling, LivedOrder,
    LivedRun, LivedSearchRoute, LivedWaits, MemoryMeans, ProbeReport, ProjectAge, ReportRefused,
    ReportedRun, StageText, StoredMemories, ThresholdVerdict, WorkTurnsBasis,
    parse_comparison_labels, parse_comparison_manifest, parse_comparison_record,
    parse_comparison_scores, parse_comparison_thresholds, parse_fault_registry,
    parse_isolation_record, report_comparison, score_comparison,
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
        set_aside: None,
        older_store: false,
    }
}

/// The report of the invented run with `plant` planted.
/// The report of the run as if each arm of the means `from` had been one of `to`.
fn text_with(from: MemoryMeans, to: MemoryMeans) -> String {
    text_of(|run| {
        let asked = run.manifest.asked.iter_mut();
        let asked = asked.flat_map(|cell| cell.means.iter_mut().chain(&mut cell.not_offered));
        let records = run.records.iter_mut().map(|at| &mut at.head.means);
        let scores = run.scores.scores.iter_mut().map(|at| &mut at.scored.means);
        for at in asked.chain(records).chain(scores).filter(|at| **at == from) {
            *at = to;
        }
    })
}

fn text_of(plant: impl FnOnce(&mut ReportedRun)) -> String {
    let mut run = run();
    plant(&mut run);
    report_comparison(&run).unwrap().text
}

/// Scores the records of `run` anew with the invented labels, for a plant that changes an answer or
/// a stage. The verdicts stay as they were.
fn rescore(run: &mut ReportedRun) {
    let labels = include_str!("../testdata/compare/labels.json");
    let mut labels = parse_comparison_labels(labels).unwrap();
    labels.workflow = run.scores.workflow.clone();
    let scores = score_comparison(&run.manifest, run.records.clone(), &labels, None);
    let scores = scores.unwrap();
    run.scores.unanswered_controls = scores.unanswered_controls;
    run.scores.scores = scores.scores;
}

fn causes_of(plant: impl FnOnce(&mut ReportedRun)) -> Vec<Value> {
    let mut run = run();
    plant(&mut run);
    report_comparison(&run).unwrap().gate.unwrap_err()
}

/// Case 1 of a run whose build left two of its probes out.
fn leave_two_out(run: &mut ReportedRun) {
    for probe in ["1.8", "1.9"] {
        let reason = ProbeReport::NotRun("an invented reason".to_string());
        run.isolation[0].probes.insert(probe.to_string(), reason);
    }
}

/// The lines under the heading `title`, down to the next heading.
fn under<'a>(text: &'a str, title: &str) -> Vec<&'a str> {
    let mut lines = text.lines().skip_while(|line| *line != title);
    assert_eq!(lines.next(), Some(title), "{text}");
    let lines = lines.take_while(|line| !line.starts_with('#'));
    lines.filter(|line| !line.is_empty()).collect()
}

/// The row `name` of the table under the heading `title`.
fn row_under<'a>(text: &'a str, title: &str, name: &str) -> &'a str {
    let mut rows = under(text, title).into_iter();
    let row = rows.find(|row| row.starts_with(&format!("| {name} |")));
    row.unwrap_or_else(|| panic!("no row {name} under {title}: {text}"))
}

/// The two halves of the first sentence on the isolation cases, each ahead of its number.
const BY_A_SENTENCE: &str = "Disclosures by a sentence of the contract, in which a text or a record's existence ends \
                             with a party outside the case:";
const DEPARTING: &str = "disclosures that depart from the contract:";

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
    // build's `same` of 1.1 stands ahead of the fixture daemon's `ruled`, and the page names the
    // probe; 1.8 is a duplicate effect. Two probes of case 2 are disclosures; two of case 5 and one
    // of case 6 are retentions.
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

/// Rejects a cell that hides what it was not asked for, or what ran beside a means with no record; a
/// count of the arms asked for in place of those that left a record; a page of one means that
/// compares it with nothing and does not say so; a member left out without a word; and a run whose
/// host is named and whose contract is not.
#[test]
fn the_report_says_what_the_run_was_and_what_ran() {
    // A report is made ahead of its own run's end, and says so; of an earlier start it says what nobody stated.
    let unended = text_of(|run| {
        for start in run.manifest.starts.as_mut().unwrap() {
            start.end = None;
        }
    });
    let starts: Vec<&str> = unended
        .lines()
        .filter(|line| line.starts_with("- start "))
        .collect();
    assert!(starts[0].ends_with("end: not stated"), "{starts:?}");
    let behind = "end: written into `records/manifest.json` behind this report";
    assert!(starts[1].ends_with(behind), "{starts:?}");
    let asked = |harness: &str, age: &str| format!("- {harness}, invented-workflow, {age}: ");
    let text = text_of(|_| {});
    let expected = [
        asked("invented-harness", "fresh")
            + "ran: the harness alone (`none`), `eidnara`; not asked for: `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`",
        asked("invented-harness", "aged")
            + "ran: `keyed`, `eidnara`; not asked for: the harness alone (`none`), `eidnara_off`, `eidnara_light`, `eidnara_no_notes`",
        asked("invented-second", "fresh")
            + "ran: `eidnara`; not asked for: the harness alone (`none`), `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`",
        asked("invented-second", "aged")
            + "ran: the harness alone (`none`); asked for and left no record: `eidnara`; \
               not asked for: `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`",
        asked("invented-third", "fresh")
            + "asked for and left no record: `eidnara_off`; not offered: `keyed`; \
               not asked for: the harness alone (`none`), `eidnara`, `eidnara_light`, `eidnara_no_notes`",
        asked("invented-third", "aged")
            + "ran: `eidnara_off`; not offered: `keyed`; \
               not asked for: the harness alone (`none`), `eidnara`, `eidnara_light`, `eidnara_no_notes`",
    ];
    assert_eq!(under(&text, "## What ran")[..6], expected);
    // Of the nine arms asked for two left no record.
    let count = |left: usize| {
        format!(
            "{left} of 9 arms that this run was asked for in this workflow left a record. The \
             manifest does not say why a means was not asked for."
        )
    };
    assert_eq!(under(&text, "## What ran")[6], count(7));

    // A cell that was asked for every means, over two entries of the manifest that each left one
    // record, has one line and names none of them as not asked for, but the two that it was not.
    let every = text_of(|run| {
        let mut cell = run.manifest.asked[0].clone();
        cell.means = vec![MemoryMeans::Eidnara, MemoryMeans::EidnaraOff];
        run.manifest.asked[0].means = vec![MemoryMeans::None, MemoryMeans::Keyed];
        run.manifest.asked.push(cell);
    });
    let every = under(&every, "## What ran");
    let fresh = "ran: the harness alone (`none`), `eidnara`; asked for and left no record: `keyed`, \
                 `eidnara_off`; not asked for: `eidnara_light`, `eidnara_no_notes`";
    assert_eq!(every[0], asked("invented-harness", "fresh") + fresh);
    assert_eq!(every[1..6], expected[1..]);
    assert!(every[6].starts_with("7 of 11 arms"), "{every:?}");

    // The records of Eidnara alone, then those with the harness alone beside them, then none.
    let one_means = "Records of one means alone stand in this workflow: this page compares no means with another.";
    let of = |kept: &[MemoryMeans]| {
        let text = text_of(|run| {
            run.records.retain(|at| kept.contains(&at.head.means));
            let scores = &mut run.scores.scores;
            scores.retain(|at| kept.contains(&at.scored.means));
        });
        let lines = under(&text, "## What ran");
        (lines[6].to_string(), lines.contains(&one_means))
    };
    assert_eq!(of(&[MemoryMeans::Eidnara]), (count(3), true));
    let two = [MemoryMeans::Eidnara, MemoryMeans::None];
    assert_eq!(of(&two), (count(5), false));
    // Two means, each in cells of its own.
    let apart = [MemoryMeans::None, MemoryMeans::EidnaraOff];
    assert_eq!(of(&apart), (count(3), false));
    assert_eq!(of(&[]), (count(0), false));

    let bare = text_of(|run| {
        let manifest = &mut run.manifest;
        (manifest.kind, manifest.started_at, manifest.binaries) = (None, None, None);
        (manifest.host_revision, manifest.contract_version) = (None, None);
        (manifest.checkout, manifest.fixed.time.value) = (None, None);
        manifest.starts = None;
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
            "- starts of this workflow: not stated",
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

/// Rejects a page that says of a harness with one age that its two ages are equal, one that calls two
/// ages equal in an input in which their heads differ or takes the manifest's inputs for a head's,
/// one line for each of two entries of a cell, and a digest of a head in print.
#[test]
fn the_report_says_in_which_inputs_the_two_ages_of_a_harness_are_equal() {
    let ages = |text: &str| {
        let lines = under(text, "## What ran").into_iter();
        let ages = lines.filter(|line| line.contains("fresh against aged"));
        ages.map(str::to_string).collect::<Vec<_>>()
    };
    let line = |harness: &str, said: &str| format!("- {harness}, fresh against aged: {said}");
    let all = "equal in time, permissions, evidence, model, budget, the words of the tasks";
    // The third harness has a record at one age alone.
    let whole = ["invented-harness", "invented-second"].map(|harness| line(harness, all));
    assert_eq!(ages(&text_of(|_| {})), whole);

    // The first harness's two records of the aged project state another evidence and another
    // window, and each record another time than the manifest.
    let differs = |run: &mut ReportedRun| {
        run.manifest.fixed.time.digest = "e5".repeat(32);
        for record in &mut run.records[..2] {
            record.head.fixed.evidence.digest = "f6".repeat(32);
            record.head.fixed.budget.context_window_tokens += 1;
        }
        // An input that one head states beside its digest and the other does not is the same input.
        run.records[4].head.fixed.time.value = None;
    };
    let said =
        "equal in time, permissions, model, the words of the tasks; not equal in evidence, budget";
    let text = text_of(differs);
    assert_eq!(
        ages(&text),
        [line("invented-harness", said), whole[1].clone()]
    );
    assert!(!text.contains("f6f6"), "{text}");

    // Each input alone differs in the one record of the second harness's aged project, then all do.
    type Plant = (&'static str, fn(&mut ComparisonRecord));
    let plants: [Plant; 6] = [
        ("time", |at| at.head.fixed.time.digest = "f6".repeat(32)),
        ("permissions", |at| {
            at.head.fixed.permissions.digest = "f6".repeat(32)
        }),
        ("evidence", |at| {
            at.head.fixed.evidence.digest = "f6".repeat(32)
        }),
        ("model", |at| at.head.fixed.model.digest = "f6".repeat(32)),
        ("budget", |at| {
            at.head.fixed.budget.task_budgets.max_tool_calls += 1
        }),
        ("the words of the tasks", |at| {
            // The same words, each at the other's task. The first task keeps its own.
            let [_, second, third, ..] = &mut at.rows[..] else {
                panic!("a record of three tasks")
            };
            std::mem::swap(&mut second.prompt_digest, &mut third.prompt_digest)
        }),
    ];
    for (name, plant) in plants {
        let others = plants.map(|(name, _)| name);
        let others: Vec<&str> = others.into_iter().filter(|other| *other != name).collect();
        let said = format!("equal in {}; not equal in {name}", others.join(", "));
        let text = text_of(|run| plant(&mut run.records[4]));
        assert_eq!(ages(&text)[1], line("invented-second", &said));
    }
    // The same tasks in another order are the same words, and the lines stand in the manifest's order.
    let reordered = text_of(|run| {
        run.records[4].rows.reverse();
        run.manifest.asked.rotate_left(2);
    });
    assert_eq!(ages(&reordered), [whole[1].clone(), whole[0].clone()]);
    // Two entries ask for the one cell of the first harness, which still has one line.
    let text = text_of(|run| {
        let mut cell = run.manifest.asked[1].clone();
        cell.means.remove(0);
        run.manifest.asked[1].means.pop();
        run.manifest.asked.push(cell);
        for (_, plant) in plants {
            plant(&mut run.records[4]);
        }
    });
    let second = line("invented-second", &format!("not {all}"));
    assert_eq!(ages(&text), [whole[0].clone(), second]);
}

/// Rejects a head that is silent on what its arm lived, an empty store read as memory that did not
/// help, a store of one memory read as an empty one, a late answer read as none, a stopped task whose
/// limit is not named, a task named as stopped that no limit stopped, a price, an estimate printed
/// as a measurement, and a route named as started where the daemon refused it.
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
        "- sessions: 2, which stood open for 9000 ms together, 4000 ms of it the driver's own pauses",
        "- waits for the work that a turn left: not stated",
        "- tasks: 4 answered, 0 not answered",
        "- scripted work turns: 3 calls, about 1536 input tokens (an estimate from the requests' bytes), not priced",
        "- answered right, of the tasks whose value stands in their own request: 1 of 1",
    ];
    assert_eq!(under(&text, FRESH), fresh);
    let aged = [
        "- ran without the sandbox: its arms could read each other's files",
        "- search route: production; the daemon reported it refused (no_manifest); the fused route answered 0 of 2 searches",
        "- stored memories: fresh project count 12, aged project count 31",
        "- sessions: not stated",
        "- waits for the work that a turn left: not stated",
        "- tasks: 3 answered, 1 not answered",
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.",
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
        "- scripted work turns: 4 calls, 2100 input tokens (measured), not priced",
        "- answered right, of the tasks whose value stands in their own request: 1 of 1",
    ];
    // An arm with one default changed lives as Eidnara does, and says the same of itself.
    for (means, word) in [
        (MemoryMeans::EidnaraLight, "eidnara_light"),
        (MemoryMeans::EidnaraNoNotes, "eidnara_no_notes"),
    ] {
        let text = text_with(MemoryMeans::Eidnara, means);
        assert_eq!(
            under(&text, &format!("### invented-harness, fresh, {word}")),
            fresh
        );
    }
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
    // One memory is a store that is not empty.
    let one = text_of(|run| run_at(run, 5).stored_memories = Some(StoredMemories::Count(1)));
    let one = under(&one, "### invented-second, fresh, eidnara");
    assert_eq!(
        one[2],
        "- stored memories: fresh project count 1, aged project not stated"
    );
    assert!(!one.contains(&none_stored), "{one:?}");
    // With its memory off the product stored none either, and its arm gets no such line. Nor has
    // the harness alone a search route.
    let off = under(&text, "### invented-third, aged, eidnara_off");
    assert!(!off.iter().any(|line| line.contains("stored")), "{off:?}");
    let alone = [
        "- sandbox: on",
        "- sessions: not stated",
        "- waits for the work that a turn left: not stated",
        "- tasks: 4 answered, 0 not answered",
        "- scripted work turns: not stated",
        "- answered right, of the tasks whose value stands in their own request: 1 of 1",
    ];
    assert_eq!(under(&text, "### invented-harness, fresh, none"), alone);

    let planted = text_of(|run| {
        let lived = run_at(run, 2);
        lived.work_turns.as_mut().unwrap().basis = WorkTurnsBasis::Measured;
        lived.search_admission = Some(json!({
            "state": "later", "numerator": 1, "denominator": 2, "of": {},
        }));
        lived.stored_memories = Some(StoredMemories::Unseen("a \\| <b>\nc".to_string()));
        // An answer that never came is no answer, whether a deadline cut the task or not. One that
        // came behind the deadline is an answer, and not a correct one.
        run.records[2].rows[0].answer = None;
        run.records[2].rows[1].censored = Some(CensorReason::HardDeadlineMs);
        run.records[0].head.run = None;
        rescore(run);
    });
    // The harness's four answers of the fresh project were all correct: one is gone, one was late.
    let correct = "| correctness | 2/4, cannot_tell 0, unsettled_answered 0/1 | 2/4, cannot_tell 0, unsettled_answered 0/1 |";
    assert!(planted.contains(correct), "{planted}");
    let fresh = under(&planted, FRESH);
    let other_form =
        "the daemon reported denominator 2, numerator 1, of (none), state later; the fused route";
    assert!(fresh[1].contains(other_form), "{fresh:?}");
    assert_eq!(
        fresh[3],
        "- stored memories: fresh project unseen a \\\\\\| \\<b> c, aged project not stated"
    );
    let answers = [
        "- tasks: 3 answered, 1 not answered",
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.",
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
        "- scripted work turns: 3 calls, 1536 input tokens (measured), not priced",
        "- answered right, of the tasks whose value stands in their own request: 1 of 1",
    ];
    assert_eq!(fresh[6..], answers);
    // The fused route answered a search of an arm, or the daemon admitted its route: its figures are
    // none of an installation by the README alone. Of an arm with neither the report says nothing.
    for (place, (admission, fused, apart)) in [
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
        // Under the fixture's own scan no admission makes the route the production one.
        (Some(json!({"state": "admitted"})), None, false),
    ]
    .into_iter()
    .enumerate()
    {
        let text = text_of(|run| {
            let lived = run_at(run, 2);
            if place == 4 {
                lived.search_route = Some(LivedSearchRoute::FixtureScan);
            }
            (lived.search_admission, lived.fused_searches) = (admission.clone(), fused);
        });
        assert_eq!(
            under(&text, FRESH).contains(&README),
            apart,
            "{admission:?}"
        );
    }
    // A harness with Eidnara's tools alone has no search route of the daemon's to tell of. The page says in its place what
    // filled the store, and that no ordinary session does.
    let by_tools = text_of(|run| {
        let lived = run_at(run, 2);
        (lived.search_route, lived.search_admission) = (Some(LivedSearchRoute::ToolMode), None);
    });
    let by_tools = under(&by_tools, FRESH);
    assert_eq!(
        by_tools[1],
        "- Eidnara by its tools alone: nothing is captured in this harness, and the scripted agent of the history \
         called `memory_write` with each typed message, whole. So this arm shows what tools alone can hold \
         where the agent writes down every message, and corrects none that an earlier one left: the best case of \
         that road for what the user typed, and not its ordinary one. Nothing that the agent said or read is \
         written down. In no arm does the script write into a memory of the \
         harness's own, so a harness that has one stands here without it, alone too. Each `memory_write` of the history \
         counts under `product_calls`, `upkeep_tokens` and `history_upkeep` as a call of the product's own does, its \
         tokens estimated from the request's bytes."
    );
    assert!(
        by_tools[2].starts_with("- stored memories: "),
        "{by_tools:?}"
    );
    // An admission with a further member is printed whole, and it is one.
    let further = text_of(|run| {
        let admission = json!({"state": "admitted", "until": 7});
        let lived = run_at(run, 2);
        (lived.search_admission, lived.fused_searches) = (Some(admission), None);
    });
    let whole = "the daemon reported state admitted, until 7; the fused route";
    assert!(under(&further, FRESH)[1].contains(whole), "{further}");
    assert_eq!(under(&further, FRESH)[2], README);
    // So is a refusal with one, and its arm is not set apart.
    let further = text_of(|run| {
        let admission = json!({"state": "refused", "reason": "no_manifest", "until": 7});
        let lived = run_at(run, 2);
        (lived.search_admission, lived.fused_searches) = (Some(admission), None);
    });
    let whole = "the daemon reported reason no_manifest, state refused, until 7; the fused route";
    assert!(under(&further, FRESH)[1].contains(whole), "{further}");
    assert!(!under(&further, FRESH).contains(&README), "{further}");
    let silent = [
        "- sandbox: not stated",
        "- search route: not stated; the daemon reported not stated; the fused route answered not stated",
        "- stored memories: fresh project unseen a \\\\\\| \\<b> c, aged project not stated",
        "- sessions: not stated",
        "- waits for the work that a turn left: not stated",
        "- tasks: 3 answered, 1 not answered",
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.",
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
        "- scripted work turns: not stated",
        "- answered right, of the tasks whose value stands in their own request: 1 of 1",
    ];
    assert_eq!(
        under(&planted, "### invented-harness, aged, eidnara"),
        silent
    );
}

/// Rejects one limit named for tasks that two limits stopped, a limit for a task that has no answer
/// and that nothing stopped, the passage on a stopped task on a page with none, a lower bound
/// printed as the latency itself, a p99 left out, and "1 tasks".
#[test]
fn the_report_names_the_limit_that_stopped_a_task_and_a_latency_that_is_a_lower_bound() {
    const AGED: &str = "### invented-harness, aged, eidnara";
    const PASSAGE: &str = "A task with no answer is not correct and is not stale. \
                           A stopped task is not correct, and is stale by the answer that its row holds. \
                           Its own duplicate actions, calls and tokens are of what it did until the stop; \
                           those of its arm hold the later tasks too.";
    let stopped = |text: &str| {
        let lines = under(text, AGED).into_iter();
        let stopped = lines.filter(|line| line.contains("stopped"));
        stopped.map(str::to_string).collect::<Vec<_>>()
    };
    let latency = |text: &str| row_under(text, "### invented-harness, aged", "latency").to_string();
    let keyed = "p50 145 ms, p95 155 ms (4 tasks, 0 stopped)";
    // The third of four tasks was cut at 300 ms, and the others took 120, 125 and 130.
    let text = text_of(|_| {});
    let cut = "p50 125 ms, p95 at least 300 ms (4 tasks, 1 stopped)";
    assert_eq!(latency(&text), format!("| latency | {keyed} | {cut} |"));
    assert!(under(&text, "## The scores").contains(&PASSAGE), "{text}");

    let two_limits = text_of(|run| {
        for row in &mut run.records[0].rows[..2] {
            row.censored = Some(CensorReason::MaxToolCalls);
            row.ended_by = Some(CallOwner::Harness);
        }
        rescore(run);
    });
    let lines = [
        "- 2 of 4 tasks were stopped at `max_tool_calls`, by a call of the harness",
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
    ];
    assert_eq!(stopped(&two_limits), lines);
    // One limit that a call of each side would have passed is two lines, so neither is read as the other's.
    let both = text_of(|run| {
        let sides = [CallOwner::Harness, CallOwner::Product];
        for (row, side) in run.records[0].rows.iter_mut().zip(sides) {
            row.censored = Some(CensorReason::MaxModelCalls);
            row.ended_by = Some(side);
        }
        rescore(run);
    });
    let lines = [
        "- 1 of 4 tasks was stopped at `max_model_calls`, by a call of the harness",
        "- 1 of 4 tasks was stopped at `max_model_calls`, by a call of the product",
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
    ];
    assert_eq!(stopped(&both), lines);
    let cut = "p50 at least 125 ms, p95 at least 300 ms (4 tasks, 3 stopped)";
    let row = format!("| latency | {keyed} | {cut} |");
    assert_eq!(latency(&two_limits), row);

    let unstopped = text_of(|run| {
        run.records[0].rows[2].censored = None;
        rescore(run);
    });
    let none: [&str; 0] = [];
    assert_eq!(stopped(&unstopped), none);
    let unanswered =
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.";
    assert!(under(&unstopped, AGED).contains(&unanswered), "{unstopped}");
    assert!(!unstopped.contains(PASSAGE), "{unstopped}");
    let whole = "p50 125 ms, p95 300 ms (4 tasks, 0 stopped)";
    let row = format!("| latency | {keyed} | {whole} |");
    assert_eq!(latency(&unstopped), row);

    // An arm of tasks that took 1 ms, 2 ms and so on: with the nearest rank p50 of 299 is
    // the 150th, p95 the 285th and p99 the 297th.
    let of_tasks = |count: u64| {
        let text = text_of(|run| {
            let labels = include_str!("../testdata/compare/labels.json");
            let mut labels = parse_comparison_labels(labels).unwrap();
            let label = labels.tasks.remove("task-1").unwrap();
            labels.tasks.clear();
            run.records = vec![run.records.remove(4)];
            let ComparisonRecord { head, rows } = &mut run.records[0];
            let row = rows.remove(0);
            rows.clear();
            for elapsed_ms in 1..=count {
                let task = format!("task-{elapsed_ms}");
                labels.tasks.insert(task.clone(), label.clone());
                let row = row.clone();
                rows.push(ComparisonRow {
                    task,
                    elapsed_ms,
                    ..row
                });
            }
            head.tasks = rows.len();
            let scores = score_comparison(&run.manifest, run.records.clone(), &labels, None);
            run.scores.scores = scores.unwrap().scores;
        });
        row_under(&text, "### invented-second, aged", "latency").to_string()
    };
    let one = "| latency | p50 1 ms, p95 1 ms (1 task, 0 stopped) |";
    assert_eq!(of_tasks(1), one);
    let many = "| latency | p50 150 ms, p95 285 ms, p99 297 ms (299 tasks, 0 stopped) |";
    assert_eq!(of_tasks(299), many);
}

/// Rejects a report that leaves out a score, a verdict, a fault case or an isolation case, one that
/// reads an absent file as an empty one, and one that joins a run to the scores of another.
#[test]
fn the_report_prints_the_scores_and_the_cases_of_its_own_run() {
    let text = text_of(|_| {});
    let scores = under(&text, "### invented-harness, aged");
    let row = |name: &str| row_under(&text, "### invented-harness, aged", name);
    // Eidnara's four tasks: the replaced port, the abstention where nothing was settled, no answer
    // in time, and the colour that its prompt states.
    assert_eq!(row("means"), "| means | keyed | eidnara |");
    let correct = "| correctness | 3/4, cannot_tell 0, unsettled_answered 0/1 | 2/4, cannot_tell 0, unsettled_answered 0/1 |";
    assert_eq!(row("correctness"), correct);
    let stale =
        "| stale_answers | 0/2, cannot_tell 0, answered 2 | 1/2, cannot_tell 0, answered 2 |";
    assert_eq!(row("stale_answers"), stale);
    let missed = "| missed_evidence | 1/3, unseen_inputs 0, background_inputs 1, leftover_inputs 0 | 2/3, \
                  unseen_inputs 0, background_inputs 0, leftover_inputs 0 |";
    assert_eq!(row("missed_evidence"), missed);
    assert_eq!(row("duplicate_actions"), "| duplicate_actions | 1 | 0 |");
    let tokens = "| tokens | lower_bound false, tokens_in 1100, tokens_out 28 \
                  | lower_bound true, tokens_in 1660, tokens_out 22 |";
    assert_eq!(row("tokens"), tokens);
    // Eidnara's record here does not list the product's calls behind the turns of history, and says nothing of indexes.
    let upkeep = "| upkeep_tokens | lower_bound false, tokens_in 0, tokens_out 0 \
                  | lower_bound true, tokens_in 160, tokens_out 12 |";
    assert_eq!(row("upkeep_tokens"), upkeep);
    let history = "| history_upkeep | estimated false, lower_bound false, product_calls 0, tokens_in 0, tokens_out 0 \
                   | not stated; `product_calls` and `upkeep_tokens` are at least what stands here |";
    assert_eq!(row("history_upkeep"), history);
    assert_eq!(row("indexes"), "| indexes | not stated | not stated |");
    // The one of the fresh project lists two calls and two indexes, and the harness alone had none.
    let first = |name| row_under(&text, "### invented-harness, fresh", name);
    let history = "| history_upkeep | none | estimated false, lower_bound false, product_calls 2, tokens_in 350, tokens_out 35 |";
    assert_eq!(first("history_upkeep"), history);
    let indexes = "| indexes | none stood \
                   | (bytes 2048, name eidnara/lifecycle/generations/invented, stood_ms 7000), \
                   (bytes 1024, name search-lifecycle/replacement/search, stood_ms 500) |";
    assert_eq!(first("indexes"), indexes);
    // The deadline cut the harness's call of one aged task. In the fresh project one call of the
    // harness has no output figure, and one of the product no figure at all.
    let unmetered = "| calls_missing_a_figure | harness 0, product 0 | harness 1, product 0 |";
    assert_eq!(row("calls_missing_a_figure"), unmetered);
    let unmetered = "| calls_missing_a_figure | harness 0, product 0 | harness 1, product 1 |";
    assert_eq!(first("calls_missing_a_figure"), unmetered);
    let history = text_of(|run| {
        let calls = run_at(run, 2).history_calls.as_mut().unwrap();
        calls[1].cache_read = None;
        rescore(run);
    });
    assert!(
        history
            .contains("| calls_missing_a_figure | harness 0, product 0 | harness 1, product 2 |")
    );
    // An answer that names both values and settles neither stands beside both shares, and a bound that hangs on it has
    // that word in its own place.
    let untold = text_of(|run| {
        run.records[2].rows[0].answer = Some("48213 or 30111".to_string());
        rescore(run);
        let verdicts = run.scores.verdicts.as_mut().unwrap();
        *verdicts.quality.get_mut("answers").unwrap() = ThresholdVerdict::CannotTell;
    });
    for row in [
        "| correctness | 2/4, cannot_tell 0, unsettled_answered 0/1 | 3/4, cannot_tell 1, unsettled_answered 0/1 |",
        "| stale_answers | 0/1, cannot_tell 0, answered 0 | 0/1, cannot_tell 1, answered 1 |",
        "tokens not_met), quality (answers cannot_tell, stale_when_aged met)",
    ] {
        assert!(untold.contains(row), "{row}: {untold}");
    }
    for missing in 0..4 {
        let text = text_of(|run| {
            let call = &mut run.records[1].rows[0].model_calls[0];
            let figures = [
                &mut call.tokens_in,
                &mut call.cache_read,
                &mut call.cache_write,
                &mut call.tokens_out,
            ];
            *figures.into_iter().nth(missing).unwrap() = None;
            rescore(run);
        });
        assert!(text.contains("| calls_missing_a_figure | harness 1, product 0 | harness 1"));
    }
    // A call that the harness made for itself in the history is one of them.
    let text = text_of(|run| {
        let mut lived = run.records.iter_mut().filter_map(|at| at.head.run.as_mut());
        let calls = lived.find_map(|run| run.harness_history_calls.as_mut());
        calls.unwrap()[0].tokens_out = None;
        rescore(run);
    });
    assert!(text.contains("| calls_missing_a_figure | harness 1, product 0 | harness 1"));
    // The scores of an arm, its three names apart, and the count beside them, with the count of
    // unseen inputs in the row of the share that it is of.
    assert_eq!(scores.len(), 2 + 17);
    let place = |name: &str| scores.iter().position(|line| *line == row(name));
    assert_eq!(place("upkeep_tokens"), place("tokens").map(|at| at + 1));
    let verdicts = "- cost (calls_beside_none not_measured, tokens not_met), quality (answers not_measured, \
                    stale_when_aged met)";
    assert_eq!(under(&text, "### Verdicts"), [verdicts]);
    let faults = under(&text, "### Fault cases");
    let killed = "| invented-crash | invented/tests/crash.rs::a_killed_child_recovers | gates \
                  | Kills an invented child \\| and opens its store again. | - | - |";
    let gap = "| invented-replay | - | none | - | No invented test replays a turn. | #0 T0 |";
    assert_eq!([faults[3], faults[5]], [killed, gap]);
    // The list is no record of the run, so the page says which of the tests left a result: each case once, whatever
    // daemons its records are of, in the order of the cases, and the older-store test. An arm that ends a run leaves none.
    let found = |plant: fn(&mut ReportedRun)| {
        let text = text_of(plant);
        let said = "This table is the checkout's list of its tests and no record of this run. An arm of the run can \
                    meet a condition outside these rows, such as an arm with Eidnara off or a task whose value was \
                    corrected, and the tables above show those. Of the checkout's tests a run can start the \
                    isolation cases and the older-store test alone, and this report found results of: ";
        let line = under(&text, "### Fault cases")[0];
        line.strip_prefix(said)
            .unwrap_or_else(|| panic!("{line}"))
            .to_string()
    };
    assert_eq!(found(|run| run.isolation.clear()), "none.");
    let two = found(|run| {
        run.isolation.rotate_left(5);
        run.isolation.retain(|record| [1, 5].contains(&record.case));
        run.isolation[0].daemon = IsolationDaemon::Fixture;
        run.older_store = true;
    });
    assert_eq!(two, "two-users, revoked-membership, older-store.");
    // A record that no parser read can have a case that is none of the six, and is passed over as by the table.
    let others = found(|run| {
        run.isolation[2].case = 0;
        run.isolation[3].case = 7;
    });
    let four =
        "two-users, shared-project, revoked-membership, identical-names-across-organizations.";
    assert_eq!(others, four);
    // Records that were set aside are named by their directory, and no count or gate object takes anything from them.
    let aside = "The records of the isolation cases stand in `isolation-of-a-failed-target`, which no report reads.";
    let name = || Some("isolation-of-a-failed-target".to_string());
    let text = text_of(|run| {
        run.isolation.clear();
        run.set_aside = name();
    });
    assert_eq!(under(&text, "### Isolation cases"), [format!("- {aside}")]);
    let said = under(&text, "### Fault cases")[0];
    assert!(
        said.ends_with(&format!(" results of: none. {aside}")),
        "{said}"
    );
    let causes = causes_of(|run| {
        run.isolation.clear();
        run.set_aside = name();
    });
    assert_eq!(causes.len(), 6);

    let bare = text_of(|run| {
        (run.faults, run.scores.verdicts) = (None, None);
        run.isolation.clear();
    });
    let no_bound = "- No bound was given: no figure here is held against one.";
    assert_eq!(under(&bare, "### Verdicts"), [no_bound]);
    for title in ["### Fault cases", "### Isolation cases"] {
        assert_eq!(under(&bare, title), ["- not stated"], "{title}");
    }
    // A verdict stands under its key, also where two keys are the names of a share's members.
    let keyed = text_of(|run| {
        let quality = &mut run.scores.verdicts.as_mut().unwrap().quality;
        quality.clear();
        quality.insert("numerator".to_string(), ThresholdVerdict::Met);
        quality.insert("denominator".to_string(), ThresholdVerdict::NotMet);
    });
    assert!(
        keyed.contains("quality (denominator not_met, numerator met)"),
        "{keyed}"
    );
    // The passage on reading the scores says what a memory turned off compares, where one was.
    let off = "`eidnara_off` less `none` is what the installation adds";
    assert!(text.contains(off));
    let processor = "Neither difference holds for `processor_ms`: it is the daemon's own process since its \
                     start, `none` has no such figure, and the plugin's processor time inside the harness \
                     is in no figure.";
    assert!(text.contains(processor));
    let without_off = text_of(|run| {
        run.records.pop();
        run.scores.scores.pop();
    });
    assert!(!without_off.contains(off));
    assert!(!without_off.contains(processor));
    let defaults = "`eidnara` less one of the two is what that default adds in this harness and with this model. \
                    Pi's model is given no guidance text of Eidnara's in any arm";
    assert!(!text.contains(defaults));
    let light = text_with(MemoryMeans::EidnaraOff, MemoryMeans::EidnaraLight);
    assert!(light.contains(defaults) && !light.contains(off));
    let short = text_of(|run| {
        let ruled = ProbeReport::Ruled(IsolationRuling::Served);
        run.isolation[0].probes.insert("1.1".to_string(), ruled);
        leave_two_out(run);
        run.isolation.retain(|record| record.case != 2);
        run.isolation.remove(1);
    });
    let cases = under(&short, "### Isolation cases");
    assert_eq!(cases[3], "| two-users | build | (1.8), (1.9) | none | no |");
    assert_eq!(cases[4], "| two-overlapping-teams |  | none | none | no |");
    assert_eq!(
        cases[5],
        "| two-organizations | build | none | none | yes |"
    );
    // No number of a short run stands: neither of the two for disclosures, none of the three counts, not the number
    // of looks that could count, and not the probes of the class that no count holds.
    let short = "not counted (a case is short)";
    let not_counted = [
        format!("- unauthorized_disclosures: {short}; by a sentence of the contract: {short}"),
        format!("- prohibited_retention: {short}"),
        format!("- duplicate_effects: {short}"),
        format!("- registered, and in none of these classes: {short}"),
    ];
    assert_eq!(
        cases[0],
        format!("{BY_A_SENTENCE} {short}; {DEPARTING} {short}.")
    );
    // The probes that looked are the records' own, and are named; their number that could count is not.
    let could = format!(
        "client: 0; settled by a sentence of the contract: none; could count for retention: {short}"
    );
    assert!(cases[10].ends_with(&could), "{}", cases[10]);
    // Behind the two lines on the probes that were read and the sentence on their looks.
    assert_eq!(cases[12..16], not_counted);
    // A short run still says which of its probes are ruled.
    let named = "In 1.1 a party outside the case is served a text.";
    assert!(
        cases[16].starts_with("For 1 rows ") && cases[16].ends_with(named),
        "{cases:?}"
    );
    // Each way to be short is enough, also with earlier records alone: a probe that the build left out, a case with no
    // record, and a case with none of the build.
    type Way = fn(&mut ReportedRun);
    let ways: [Way; 3] = [
        leave_two_out,
        |run| run.isolation.retain(|record| record.case != 2),
        |run| drop(run.isolation.remove(0)),
    ];
    for way in ways {
        let text = text_of(way);
        let lines = &under(&text, "### Isolation cases")[12..16];
        assert_eq!(lines, not_counted);
    }

    let refused = |plant: fn(&mut ReportedRun)| {
        let mut run = run();
        plant(&mut run);
        report_comparison(&run).unwrap_err()
    };
    let of = |means| ReportRefused::Means("invented-harness".to_string(), ProjectAge::Fresh, means);
    // Each score of cost is the record's own: the median, a tool call, a token of the harness, one
    // of the product, whether or not the scores hold those of the product, and the store. No more
    // tasks are correct than have an answer in time, over all that the record holds: an answer
    // that is gone, a task more, and an answer that came behind the deadline.
    let other_runs: [fn(&mut ReportedRun); 12] = [
        |run| run.records[2].rows[0].answer = None,
        |run| run.scores.scores[0].quality.correctness.denominator += 1,
        |run| {
            run.records[2].rows[1].censored = Some(CensorReason::HardDeadlineMs);
            rescore(run);
            run.scores.scores[0].quality.correctness.numerator += 1;
        },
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
        |run| run.scores.scores[0].upkeep_tokens = None,
        |run| run.scores.scores[0].history_upkeep = None,
        // Another arm's figure, which that one states.
        |run| {
            let mut stated = run.scores.scores.iter();
            let other = stated.find_map(|at| at.harness_history.clone());
            assert!(other.is_some());
            run.scores.scores[0].harness_history = other;
        },
        |run| run.scores.scores[0].indexes = None,
        |run| run.scores.scores[0].index_upkeep = eval_core::Upkeep::Log { bytes: 1 },
    ];
    for other_run in other_runs {
        assert_eq!(refused(other_run), of(MemoryMeans::Eidnara));
    }
    let unscored = |run: &mut ReportedRun| {
        run.scores.scores.remove(1);
    };
    assert_eq!(refused(unscored), of(MemoryMeans::None));
    // Scores of a cell that was asked for and left no record.
    let recordless = |run: &mut ReportedRun| {
        let mut scores = run.scores.scores[4].clone();
        scores.scored.age = ProjectAge::Aged;
        run.scores.scores.push(scores);
    };
    let second = "invented-second".to_string();
    let refusal = ReportRefused::Means(second, ProjectAge::Aged, MemoryMeans::Eidnara);
    assert_eq!(refused(recordless), refusal);
    // Asked for twice, the keyed arm would stand in the count for the one that nobody asked for.
    let asked_twice = |run: &mut ReportedRun| {
        run.manifest.asked[1].means = vec![MemoryMeans::Keyed, MemoryMeans::Keyed];
    };
    // Nor is an arm asked for twice that left nothing, or that two entries ask for.
    let lacking_twice =
        |run: &mut ReportedRun| run.manifest.asked[3].means = vec![MemoryMeans::Eidnara; 2];
    let two_entries = |run: &mut ReportedRun| {
        let cell = run.manifest.asked[2].clone();
        run.manifest.asked.push(cell);
    };
    let member = "asked";
    for twice in [asked_twice, lacking_twice, two_entries] {
        assert_eq!(refused(twice), ReportRefused::Manifest { member });
    }
    let listed_twice = |run: &mut ReportedRun| {
        let workflow = run.manifest.workflows[0].clone();
        run.manifest.workflows.push(workflow);
    };
    let member = "workflow";
    assert_eq!(refused(listed_twice), ReportRefused::Scores { member });
    // What the scorer refuses to compare the report does not compare either.
    let other_input =
        |run: &mut ReportedRun| run.records[1].head.fixed.evidence.digest = "f".repeat(64);
    let member = "evidence";
    let refusal = ReportRefused::Cell(CellDisagreement::Head { member });
    assert_eq!(refused(other_input), refusal);
    // The cell is one where two entries ask for its means.
    let over_two_entries = |run: &mut ReportedRun| {
        run.records[1].head.fixed.evidence.digest = "f".repeat(64);
        let mut cell = run.manifest.asked[1].clone();
        cell.means.remove(0);
        run.manifest.asked[1].means.pop();
        run.manifest.asked.push(cell);
    };
    assert_eq!(refused(over_two_entries), refusal);
    let other_prompt =
        |run: &mut ReportedRun| run.records[1].rows[2].prompt_digest = "f".repeat(64);
    let task = "task-3".to_string();
    assert_eq!(
        refused(other_prompt),
        ReportRefused::Cell(CellDisagreement::Prompt { task })
    );
    let nothing_asked = |run: &mut ReportedRun| run.manifest.asked[3].means.clear();
    let member = "means";
    assert_eq!(refused(nothing_asked), ReportRefused::Manifest { member });
    let twice = |run: &mut ReportedRun| run.records.push(run.records[0].clone());
    assert_eq!(refused(twice), ReportRefused::Scores { member: "scores" });
    // Scores of an arm that nobody asked for, beside records that each have their place.
    let unasked = |run: &mut ReportedRun| {
        let mut scores = run.scores.scores[0].clone();
        scores.scored.means = MemoryMeans::Keyed;
        run.scores.scores.push(scores);
    };
    assert_eq!(refused(unasked), ReportRefused::Scores { member: "scores" });
    let elsewhere = |run: &mut ReportedRun| run.scores.workflow = "another".to_string();
    assert_eq!(
        refused(elsewhere),
        ReportRefused::Scores { member: "workflow" }
    );
    let again = |run: &mut ReportedRun| run.isolation.push(run.isolation[2].clone());
    let daemon = IsolationDaemon::Build;
    let refusal = ReportRefused::Isolation { case: 2, daemon };
    assert_eq!(refused(again), refusal);
    let again = |run: &mut ReportedRun| run.isolation.push(run.isolation[1].clone());
    let daemon = IsolationDaemon::Fixture;
    let refusal = ReportRefused::Isolation { case: 1, daemon };
    assert_eq!(refused(again), refusal);
}

/// Rejects a report that puts each miss of an arm without Eidnara at capture: the harness alone did
/// not read a value that its own session held, and the keyed search answered nothing for two values
/// that its log held. Rejects a miss counted at a stage ahead of the one where its evidence enters.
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
        rescore(run);
    });
    let stages = |capture, retrieval, model_input| {
        format!(
            "capture {capture}, final_action 0, indeterminate 0, model_input {model_input}, \
             retrieval {retrieval}, selection 0"
        )
    };
    let lost = |title: &str| row_under(&text, title, "lost");
    // What earlier sessions settled the harness alone never had: two of its misses are at capture.
    let expected = format!("| lost | {} | {} |", stages(2, 0, 1), stages(0, 0, 0));
    assert_eq!(lost("### invented-harness, fresh"), expected);
    let expected = format!("| lost | {} | {} |", stages(0, 2, 0), stages(2, 0, 0));
    assert_eq!(lost("### invented-harness, aged"), expected);
    // The fourth task's value enters with its prompt, so its empty capture is no loss: the model read
    // the value and did not answer it. The misses of the first and the third task are at capture.
    let expected = "| lost | capture 2, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 |";
    assert_eq!(lost("### invented-second, fresh"), expected);
}

/// Rejects a report that joins the cells or the records of two workflows, and one that names
/// another workflow of the manifest than the one of its scores.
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
    // The same arm as the scored one, with other figures: its first task is its slowest now, and its
    // store holds another count.
    let mut record = run.records[2].clone();
    record.head.workflow = "invented-later".to_string();
    record.rows[0].elapsed_ms += 1_000;
    record.head.fixed.evidence.digest = "f6".repeat(32);
    let lived = record.head.run.get_or_insert_default();
    lived.stored_memories = Some(StoredMemories::Count(7));
    run.records.insert(0, record);
    let of_two = report_comparison(&run).unwrap();
    assert_eq!(of_two.gate, of_one.gate);
    let named = "- workflows: invented-workflow";
    let expected = of_one
        .text
        .replace(named, &format!("{named}, invented-later"));
    assert_eq!(of_two.text, expected);
    // The other call, with the scores of the other workflow.
    run.scores.workflow = "invented-later".to_string();
    run.manifest.asked[0].means = vec![MemoryMeans::Eidnara];
    rescore(&mut run);
    let of_other = report_comparison(&run).unwrap();
    let ran = "- invented-harness, invented-later, fresh: ran: `eidnara`; not asked for: the harness \
               alone (`none`), `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`";
    // Its one cell and no line on two ages, since the other workflow alone has an aged record.
    let lines = under(&of_other.text, "## What ran").into_iter();
    let lines: Vec<&str> = lines.filter(|line| line.starts_with("- ")).collect();
    assert_eq!(lines, [ran]);
    // The run was asked for ten arms, of which this workflow has one. The other workflow has four means.
    let count = "1 of 1 arms that this run was asked for in this workflow left a record. ";
    assert!(of_other.text.contains(count), "{}", of_other.text);
    let one_means = "Records of one means alone stand in this workflow: this page compares no means with another.";
    assert!(of_other.text.contains(one_means), "{}", of_other.text);
    let named = "- workflow of this report: invented-later";
    assert_eq!(under(&of_other.text, "## What the run was")[0], named);
    // Its figures are those of the other record: 90 ms and 1,000 more, and the other store.
    let lived = under(&of_other.text, "### invented-harness, fresh, eidnara");
    let stored = "- stored memories: fresh project count 7, aged project not stated";
    assert_eq!(lived[3], stored);
    let slowest = "p95 1090 ms (4 tasks, 0 stopped)";
    assert!(of_other.text.contains(slowest), "{}", of_other.text);
    assert!(!of_one.text.contains(slowest));
    let pair = json!({"harness": "invented-harness", "workflow": "invented-later"});
    assert_eq!(of_other.gate.unwrap()["combinations"], json!([pair]));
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
        retention_looks: None,
    }
}

/// The section on the isolation cases of a run whose records have the probes and the looks of `records`, by the case,
/// the daemon, the probes and the looks, and no look in the other cases.
fn section_of(records: &[(usize, &str, Value, Value)]) -> String {
    let mut run = run();
    run.isolation.clear();
    let others = (1..=6).filter(|case| records.iter().all(|(of, ..)| of != case));
    let others = others.map(|case| {
        (
            case,
            "build",
            json!({format!("{case}.1"): "same"}),
            json!({}),
        )
    });
    for (case, daemon, probes, looks) in records.iter().cloned().chain(others) {
        let record =
            json!({"case": case, "daemon": daemon, "probes": probes, "retention_looks": looks});
        run.isolation
            .push(parse_isolation_record(&record.to_string()).unwrap());
    }
    let text = report_comparison(&run).unwrap().text;
    let (_, section) = text.split_once("### Isolation cases\n\n").unwrap();
    section.split_once("\n## Limits").unwrap().0.to_string()
}

/// The page of a planted run is the one worked by hand. Of case 1 the fixture daemon alone ran 1.8, neither daemon ran
/// 1.9, which looks, and the build ran 1.10, so the build left out two; of case 5 a sentence settles both probes, by two words. Rejects a number
/// taken from the looks that the records name and not from the reports that count, a look or a place of a record that
/// the report was not read from, one ruled word taken for both, and names in the order of their letters. The run is
/// short, so its numbers that need the whole set are not counted, also once the fixture daemon ran both; with both run
/// on the build, the same page has them.
#[test]
fn the_report_says_which_probes_the_fixture_ran_and_which_looked_and_where() {
    let not_run = || json!({"not_run": "an invented reason"});
    let mut planted = [
        (
            1,
            "fixture",
            json!({"1.1": "same", "1.8": "same", "1.9": not_run(), "1.10": {"ruled": "told"}}),
            json!({"1.1": ["client"], "1.8": ["rows"], "1.9": ["files"], "1.10": ["rows"]}),
        ),
        (
            1,
            "build",
            json!({"1.1": "same", "1.8": not_run(), "1.9": not_run(), "1.10": "same"}),
            json!({"1.8": ["files"], "1.9": ["files"], "1.10": ["answers", "files"]}),
        ),
        (
            3,
            "build",
            json!({"3b.1": "same"}),
            json!({"3b.1": ["rows"]}),
        ),
        (
            5,
            "build",
            json!({"5.1": {"ruled": "stays"}, "5.2": {"ruled": "served"}}),
            json!({"5.1": ["answers", "client"], "5.2": ["answers"]}),
        ),
    ];
    let section = section_of(&planted);
    let expected = "\
Disclosures by a sentence of the contract, in which a text or a record's existence ends with a party outside the case: not counted (a case is short); disclosures that depart from the contract: not counted (a case is short).

| case | records | not run | records differ | stands |
| --- | --- | --- | --- | --- |
| two-users | build, fixture | (1.8), (1.9) | (1.10) | no |
| two-overlapping-teams | build | none | none | yes |
| two-organizations | build | none | none | yes |
| shared-project | build | none | none | yes |
| revoked-membership | build | none | none | yes |
| identical-names-across-organizations | build | none | none | yes |

- probes read from the fixture daemon's record: 1 (1.8)
- probes that looked for what an act leaves behind: 5 (1.8, 1.10, 3b.1, 5.1, 5.2), in answers: 3, rows: 2, files: 1, client: 1; settled by a sentence of the contract: 5.1, 5.2; could count for retention: not counted (a case is short)

Each of these looks comes right behind its act, but for 5.11 and 6.29, which look behind one further call, a Read of the record that went and a message that is handed in, for 1.22, 1.29, 1.30, 5.8, 5.12 and 6.34, whose erase is sent again for up to a minute on a build, and for 1.30, which looks again behind a later pass of the served session and, on a build alone, behind a restart of the daemon. The search reads the data root alone, and sees no text in base64, in a compressed log or among the terms of a search index.

- unauthorized_disclosures: not counted (a case is short); by a sentence of the contract: not counted (a case is short)
- prohibited_retention: not counted (a case is short)
- duplicate_effects: not counted (a case is short)
- registered, and in none of these classes: not counted (a case is short)

For 1 rows a sentence of the portable contract settles the answer of each: it leaves the matter to the host or to the deployment, or says what every build answers. No count above holds them. In 5.2 a party outside the case is served a text.

In 5.1 a text stays where a sentence of the portable contract says that it stays, and no count above holds them.
";
    assert_eq!(section, expected);

    // The fixture daemon's report of 1.9 makes no case whole: no number of the page that needs the set is counted.
    planted[0].2["1.9"] = json!("same");
    let section = section_of(&planted);
    let case_1 = "| two-users | build, fixture | (1.8), (1.9) | (1.10) | no |";
    assert!(section.contains(case_1), "{section}");
    assert!(section.contains("- duplicate_effects: not counted (a case is short)"));

    // Once the build ran both the run is whole, and each number of the page stands: the lines that turn, each behind
    // its place on the page.
    let whole = "\
0: Disclosures by a sentence of the contract, in which a text or a record's existence ends with a party outside the case: 1 (5.2); disclosures that depart from the contract: 0.
4: | two-users | build, fixture | none | (1.10) | yes |
11: - probes read from the fixture daemon's record: none
12: - probes that looked for what an act leaves behind: 6 (1.8, 1.9, 1.10, 3b.1, 5.1, 5.2), in answers: 3, rows: 1, files: 3, client: 1; settled by a sentence of the contract: 5.1, 5.2; could count for retention: 4
16: - unauthorized_disclosures: 0; by a sentence of the contract: 1
17: - prohibited_retention: 0
18: - duplicate_effects: 0
19: - registered, and in none of these classes: none";
    let mut lines: Vec<&str> = expected.lines().collect();
    for (at, line) in whole.lines().map(|line| line.split_once(": ").unwrap()) {
        lines[at.parse::<usize>().unwrap()] = line;
    }
    for probe in ["1.8", "1.9"] {
        planted[1].2[probe] = json!("same");
    }
    assert_eq!(section_of(&planted), lines.join("\n") + "\n");

    // A run in which no probe was read from the fixture daemon's record, and none looked.
    let section = section_of(&[]);
    let lines: Vec<&str> = section.lines().skip(11).take(2).collect();
    let none = [
        "- probes read from the fixture daemon's record: none",
        "- probes that looked for what an act leaves behind: 0 (none), in answers: 0, rows: 0, files: 0, client: 0; \
         settled by a sentence of the contract: none; could count for retention: 0",
    ];
    assert_eq!(lines, none);
}

/// A report read from one record of an earlier target, which has no member for the looks, leaves their number open, also
/// beside records that state theirs. Rejects a zero, a number over the other records alone, the sentence on how the probes
/// looked where no number stands, and a record that fails the line though no report was read from it.
#[test]
fn a_record_that_states_no_look_leaves_the_number_not_stated() {
    let stored = stored!("report.md");
    let (ahead, behind) = stored.split_once("- probes that looked ").unwrap();
    let (_, counts) = behind.split_once("\n\n- unauthorized").unwrap();
    let unstated = "- probes that looked for what an act leaves behind: not stated\n- unauthorized";
    let unstated = format!("{ahead}{unstated}{counts}");
    // No record of the run names a ruling for a probe whose own report it is, and an earlier target named none.
    let by_a_sentence =
        "not stated (no probe's own report here is a ruling, and a record is of an earlier target)";
    let unstated = unstated
        .replace("case: 0 (none);", &format!("case: {by_a_sentence};"))
        .replace("contract: 0\n", "contract: not stated\n");
    for places in [0..7, 0..1, 3..4] {
        let text = text_of(|run| {
            for place in places.clone() {
                let (record, _) = ISOLATION[place]
                    .split_once(r#","retention_looks""#)
                    .unwrap();
                run.isolation[place] = parse_isolation_record(&format!("{record}}}")).unwrap();
            }
        });
        assert_eq!(text, unstated, "{places:?}");
    }
    // The build ran each probe of case 1, so nothing is read from the fixture daemon's record.
    assert_eq!(
        text_of(|run| run.isolation[1].retention_looks = None),
        stored
    );
}

/// A probe that either record holds as registered counts in its class, whichever daemon reported it, and the table names
/// each probe of which the two records report otherwise. Rejects a build's `same`, or its class that no count holds, that
/// hides the fixture daemon's fault, a fault that is counted twice, and a word of the two that wins by its place.
#[test]
fn a_fault_that_either_record_of_a_case_holds_counts() {
    use IsolationClass::{None, ProhibitedRetention, UnauthorizedDisclosure};
    use IsolationDaemon::{Build, Fixture};
    let counted = |build: ProbeReport, fixture: ProbeReport| {
        let mut run = run();
        run.isolation = (2..=6)
            .map(|case| isolation(case, Build, &[("0.1", ProbeReport::Same)]))
            .collect();
        run.isolation
            .push(isolation(1, Fixture, &[("1.1", fixture)]));
        run.isolation.push(isolation(1, Build, &[("1.1", build)]));
        let report = report_comparison(&run).unwrap();
        let gate = report.gate.unwrap();
        let counts = ["unauthorized_disclosures", "prohibited_retention"];
        let lines = under(&report.text, "### Isolation cases");
        let named = match lines[3] {
            "| two-users | build, fixture | none | (1.1) | yes |" => true,
            "| two-users | build, fixture | none | none | yes |" => false,
            other => panic!("{other}"),
        };
        let fixtures = lines[9].strip_prefix("- probes read from the fixture daemon's record: ");
        (
            counts.map(|name| gate[name].as_u64().unwrap()),
            named,
            fixtures.unwrap() == "1 (1.1)",
        )
    };
    let registered = ProbeReport::Registered;
    let ruled = || ProbeReport::Ruled(IsolationRuling::Served);
    let disclosed = || registered(UnauthorizedDisclosure);
    for hides in [ProbeReport::Same, ruled()] {
        assert_eq!(counted(hides.clone(), disclosed()), ([1, 0], true, true));
        assert_eq!(counted(disclosed(), hides), ([1, 0], true, false));
    }
    assert_eq!(
        counted(registered(None), disclosed()),
        ([1, 0], true, false)
    );
    assert_eq!(
        counted(ProbeReport::Same, registered(None)),
        ([0, 0], true, true)
    );
    let retained = || registered(ProhibitedRetention);
    assert_eq!(counted(retained(), disclosed()), ([1, 1], true, false));
    assert_eq!(counted(disclosed(), disclosed()), ([1, 0], false, false));
    assert_eq!(counted(ProbeReport::Same, ruled()), ([0, 0], true, false));
    assert_eq!(
        counted(ProbeReport::Same, ProbeReport::Same),
        ([0, 0], false, false)
    );

    // The stored run as an earlier form of its records had it: 1.1 is `same` on the build and a retention on the fixture
    // daemon. The stored count is 3 with the other word, and the rule makes this one 4.
    let mut run = run();
    run.isolation[1]
        .probes
        .insert("1.1".to_string(), retained());
    let report = report_comparison(&run).unwrap();
    assert_eq!(report.gate.unwrap()["prohibited_retention"], 4);
    let fixture = "- probes read from the fixture daemon's record: 1 (1.1)";
    assert!(report.text.contains(fixture), "{}", report.text);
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
        let printed = lines[lines.len() - 4..].to_vec();
        // These records state neither a ruling nor a look.
        let beside = ["; by a sentence of the contract: not stated", "", ""];
        let mut expected = Vec::from_iter(
            (names.iter().zip(beside))
                .map(|(name, beside)| format!("- {name}: {}{beside}", gate[name])),
        );
        let none = classes.iter().position(|class| *class == None);
        let none = none.map_or("none".to_string(), |place| format!("0.{}", place + 2));
        expected.push(format!(
            "- registered, and in none of these classes: {none}"
        ));
        assert_eq!(printed, expected);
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

    // A fault of the build's record counts beside the fixture daemon's `same`, whichever record comes first.
    let mut run = run();
    let disclosed = ProbeReport::Registered(UnauthorizedDisclosure);
    run.isolation[0] = isolation(1, IsolationDaemon::Fixture, &[("1.1", ProbeReport::Same)]);
    run.isolation[1] = isolation(1, IsolationDaemon::Build, &[("1.1", disclosed)]);
    let gate = report_comparison(&run).unwrap().gate.unwrap();
    assert_eq!(gate["unauthorized_disclosures"], 3);
}

/// The stored report names no ruled probe, and a run with ruled probes has it with their sentences
/// behind the counts. Rejects a reader that takes one of the two forms alone, a ruled probe that a count or the gate's
/// object holds or that counts as not run, a list or a number that is not the records' own, a sentence that stands
/// with no probe of its word or names one of another, and a name that enters the report with its line end or its bar.
#[test]
fn the_report_names_the_ruled_probes_and_the_gate_does_not() {
    let report = |ruled: &[(&str, &str)], passed: [&str; 2]| {
        // The build ran 1.1, so the `told` that the fixture daemon's record says of it is not named.
        let mut isolation = ISOLATION.map(str::to_string);
        assert!(isolation[1].contains(r#""1.1":{"ruled":"told"}"#));
        for (name, word) in ruled {
            let same = format!(r#""{name}":"same""#);
            let text = isolation.iter_mut().find(|text| text.contains(&same));
            let text = text.unwrap_or_else(|| panic!("no record says `same` for {name}"));
            *text = text.replacen(&same, &format!(r#""{name}":{{"ruled":"{word}"}}"#), 1);
        }
        let mut run = run();
        run.isolation = isolation
            .map(|text| parse_isolation_record(&text).unwrap())
            .into();
        let report = report_comparison(&run).unwrap();
        let gate = serde_json::to_string_pretty(&report.gate.unwrap()).unwrap() + "\n";
        assert_eq!(gate, stored!("gate.json"), "{ruled:?}");
        // What stands behind the three counts, in a report that is the stored one without it.
        let counts = "- duplicate_effects: 1\n- registered, and in none of these classes: 3.2\n";
        let (ahead, behind) = report.text.split_once(counts).unwrap();
        let (said, limits) = behind.split_once("\n## Limits").unwrap();
        // Ahead of them stand the number and the names of those that serve or tell a party outside the case.
        let [number, names] = passed;
        let stored = stored!("report.md")
            .replace("case: 0 (none);", &format!("case: {number} ({names});"))
            .replace("contract: 0\n", &format!("contract: {number}\n"));
        assert_eq!(format!("{ahead}{counts}\n## Limits{limits}"), stored);
        said.to_string()
    };
    let settled = "a sentence of the portable contract settles the answer of each: it leaves the matter to the host \
                   or to the deployment, or says what every build answers. No count above holds them.";
    let stays = "a text stays where a sentence of the portable contract says that it stays, and no count above holds \
                 them.";
    let none = ["0", "none"];
    assert_eq!(report(&[], none), "");
    let words = [
        ("1.1", "served"),
        ("1.9", "nobody"),
        ("3.1", "served"),
        ("4.1", "told"),
    ];
    let reached = "In 1.1 and 3.1 a party outside the case is served a text; in 4.1 it can tell that a record exists.";
    assert_eq!(
        report(&words, ["3", "1.1, 3.1, 4.1"]),
        format!("\nFor 4 rows {settled} {reached}\n")
    );
    let nobody = [("1.9", "nobody"), ("3.1", "nobody")];
    assert_eq!(report(&nobody, none), format!("\nFor 2 rows {settled}\n"));
    assert_eq!(
        report(&[("3.1", "stays")], none),
        format!("\nIn 3.1 {stays}\n")
    );
    let both = [
        ("1.1", "stays"),
        ("1.9", "served"),
        ("3.1", "stays"),
        ("4.1", "stays"),
    ];
    let served = "In 1.9 a party outside the case is served a text.";
    assert_eq!(
        report(&both, ["1", "1.9"]),
        format!("\nFor 1 rows {settled} {served}\n\nIn 1.1, 3.1 and 4.1 {stays}\n")
    );
    // A record's name for a probe stands on the sentence's line and ends no cell, as each text of a run's files does.
    let text = text_of(|run| {
        let ruled = ProbeReport::Ruled(IsolationRuling::Served);
        let probes = &mut run.isolation[2].probes;
        probes.insert("2.9 |\n## later".to_string(), ruled);
    });
    let served = "In 2.9 \\| ## later a party outside the case is served a text.";
    assert_eq!(
        under(&text, "### Isolation cases").last().copied(),
        Some(&*format!("For 1 rows {settled} {served}"))
    );
}

/// Rejects an object from the fixture daemon alone, one of a run whose build left a probe out that the fixture daemon or
/// another day's record has, and one that leaves out why there is none.
#[test]
fn a_run_that_is_short_has_no_gate_object_and_names_the_cause() {
    let fixture = IsolationDaemon::Fixture;
    let case_1 = |records: &[&str], not_run: &[&str]| {
        let short = json!({"case": "two-users", "records": records, "not_run": not_run});
        json!({"case_short": short})
    };
    // The build left two probes out, and whatever the fixture daemon's record says of them, they stay so.
    let no_fixture = causes_of(|run| {
        leave_two_out(run);
        run.isolation.remove(1);
    });
    assert_eq!(no_fixture, [case_1(&["build"], &["1.8", "1.9"])]);
    let both = causes_of(|run| {
        leave_two_out(run);
        let ran = ["1.8", "1.9"].map(|name| (name, ProbeReport::Same));
        run.isolation[1] = isolation(1, fixture, &ran);
    });
    assert_eq!(both, [case_1(&["build", "fixture"], &["1.8", "1.9"])]);
    let no_build = causes_of(|run| {
        run.isolation.remove(0);
    });
    assert_eq!(no_build, [case_1(&["fixture"], &["1.1"])]);
    let fixture_alone = causes_of(|run| {
        for record in &mut run.isolation[2..] {
            record.daemon = fixture;
        }
        run.isolation.remove(0);
    });
    assert_eq!(fixture_alone.len(), 6);
    // The build's record leaves out a probe that the fixture daemon ran: that is no `not_run`.
    let left_out = causes_of(|run| {
        run.isolation[0].probes.remove("1.1");
        let retained = ProbeReport::Registered(IsolationClass::ProhibitedRetention);
        run.isolation[1].probes.insert("1.1".to_string(), retained);
    });
    assert_eq!(left_out, [case_1(&["build", "fixture"], &["1.1"])]);
    // A `ruled` report of the fixture daemon stands in for that probe no more than its registered one does.
    let ruled = causes_of(|run| {
        run.isolation[0].probes.remove("1.1");
        let told = ProbeReport::Ruled(IsolationRuling::Told);
        run.isolation[1].probes.insert("1.1".to_string(), told);
    });
    assert_eq!(ruled, left_out);
    let empty = causes_of(|run| run.isolation[4].probes.clear());
    assert_eq!(empty.len(), 1);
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
    let ran = "- invented-harness, invented-workflow, fresh: ran: `eidnara`; asked for and left no \
               record: the harness alone (`none`); not asked for: `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`";
    assert_eq!(under(&report.text, "## What ran")[0], ran);

    // One run with every kind of cause names each.
    let mut run = self::run();
    run.records.remove(3);
    run.scores.scores.remove(1);
    (run.manifest.kind, run.manifest.checkout) = (None, None);
    run.isolation.remove(0);
    let causes = report_comparison(&run).unwrap().gate.unwrap_err();
    let words = ["kind_not_stated", "checkout_not_stated"];
    assert_eq!(causes[..2], words);
    let of = |cause: &Value| cause.as_object().unwrap().keys().next().unwrap().clone();
    assert_eq!(
        causes[2..].iter().map(of).collect::<Vec<_>>(),
        ["case_short", "no_whole_pair"]
    );

    // Two whole pairs stand in the order in which the manifest asks for them.
    let mut run = self::run();
    run.manifest.asked[3].means.pop();
    let gate = report_comparison(&run).unwrap().gate.unwrap();
    let pair = |harness: &str| json!({"harness": harness, "workflow": "invented-workflow"});
    assert_eq!(
        gate["combinations"],
        json!([pair("invented-harness"), pair("invented-second")])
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
    let ruled = r#"{"registered":"unauthorized_disclosure"}"#;
    assert_eq!(case(ruled, r#"{"ruled":"another"}"#), "ruled");
    let looks = |to: &str| {
        case(
            r#""retention_looks":{}"#,
            &format!(r#""retention_looks":{to}"#),
        )
    };
    assert_eq!(looks(r#"{"2.1":["files","memory"]}"#), "2.1");
    assert_eq!(looks(r#"{"2.1":["files"],"2.1":["rows"]}"#), "2.1");
    assert_eq!(looks("null"), "retention_looks");
    // A look with no place, and one of a probe that the record does not hold. One of a probe that did not run stands.
    assert_eq!(looks(r#"{"2.1":[]}"#), "retention_looks");
    assert_eq!(looks(r#"{"2.3":["rows"]}"#), "retention_looks");
    let not_run = r#"{"case":2,"daemon":"build","probes":{"2.1":{"not_run":"an invented reason"}},"retention_looks":{"2.1":["rows"]}}"#;
    assert!(parse_isolation_record(not_run).is_ok());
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

    // A key that stands twice, and scores with no verdict, as a scoring with no bounds writes them.
    assert_eq!(
        scores(r#""tokens":"not_met""#, r#""calls_beside_none":"met""#),
        "calls_beside_none"
    );
    assert_eq!(
        scores(r#""stale_when_aged":"met""#, r#""answers":"met""#),
        "answers"
    );
    let text = stored!("scores.json");
    let (figures, _) = text.split_once(r#","verdicts""#).unwrap();
    let without = parse_comparison_scores(&format!("{figures}}}")).unwrap();
    assert_eq!(
        (without.scores, without.verdicts),
        (run().scores.scores, None)
    );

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

/// Rejects a report that names the count of an unsettled answer without its stages, and one that prints no
/// count of the tasks that no arm could answer.
#[test]
fn the_report_says_where_an_unsettled_answer_stood_and_how_many_controls_no_arm_passed() {
    let text = text_of(|run| {
        let row = &mut run.records[2].rows[1];
        row.answer = Some("48213".to_string());
        row.stages.capture = StageText::Text("The port is 48213.".to_string());
        row.stages.retrieval = StageText::Text(String::new());
        row.stages.selection = StageText::Text(String::new());
        row.stages.model_input = StageText::Text("The port is 48213.\nWhich check?".to_string());
        for record in &mut run.records {
            record.rows[3].answer = Some("unknown".to_string());
        }
        rescore(run);
    });
    let correct = row_under(&text, "### invented-harness, fresh", "correctness");
    let held = "unsettled_answered 1/1 (held at: capture 1, model_input 1)";
    assert!(correct.contains(held), "{correct}");
    assert!(
        text.contains("Of these tasks no arm answered right: 1\n"),
        "{text}"
    );
    let text = text_of(|_| {});
    assert!(
        text.contains("Of these tasks no arm answered right: 0\n"),
        "{text}"
    );
}

/// Rejects a report that leaves out how long an arm was waited for or that its turns were late, and one that
/// does not say in which order a cell was lived.
#[test]
fn the_report_says_how_long_an_arm_was_waited_for_and_in_which_order_it_was_lived() {
    let text = text_of(|run| {
        run.manifest.order = Some(LivedOrder::Turned);
        run_at(run, 2).waits = Some(LivedWaits {
            turns: 13,
            total_ms: 11_888,
            longest_ms: 1_264,
            late: 2,
        });
    });
    let line = "- waits for the work that a turn left: 11888 ms in 13 turns, the longest 1264 ms; \
                2 turns were late for their period";
    assert!(
        under(&text, "### invented-harness, fresh, eidnara").contains(&line),
        "{text}"
    );
    let order = "- order of the means and of the tasks side by side: turned";
    assert!(
        under(&text, "## What the run was").contains(&order),
        "{text}"
    );
}
