//! The report of a comparison run and the gate's object. The run under
//! `testdata/compare/run-invented-report/` is invented, as is each value planted here: six cells
//! asked for, of which four lack no record. The labels and the thresholds of its scores are the
//! invented ones beside it.

use eval_core::{
    BinaryDigest, CellDisagreement, CensorReason, ComparedBinary, ComparisonFault, ComparisonKind,
    ComparisonRecord, ComparisonRow, IsolationClass, IsolationDaemon, IsolationRecord, LivedRun,
    LivedSearchRoute, MemoryMeans, ProbeReport, ProjectAge, ReportRefused, ReportedRun, StageText,
    StoredMemories, ThresholdVerdict, WorkTurnsBasis, parse_comparison_labels,
    parse_comparison_manifest, parse_comparison_record, parse_comparison_scores,
    parse_comparison_thresholds, parse_fault_registry, parse_isolation_record, report_comparison,
    score_comparison,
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

/// Scores the records of `run` anew with the invented labels, for a plant that changes an answer or
/// a stage. The verdicts stay as they were.
fn rescore(run: &mut ReportedRun) {
    let labels = include_str!("../testdata/compare/labels.json");
    let mut labels = parse_comparison_labels(labels).unwrap();
    labels.workflow = run.scores.workflow.clone();
    let scores = score_comparison(&run.manifest, run.records.clone(), &labels, None);
    run.scores.scores = scores.unwrap().scores;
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

/// The row `name` of the table under the heading `title`.
fn row_under<'a>(text: &'a str, title: &str, name: &str) -> &'a str {
    let mut rows = under(text, title).into_iter();
    let row = rows.find(|row| row.starts_with(&format!("| {name} |")));
    row.unwrap_or_else(|| panic!("no row {name} under {title}: {text}"))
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

/// Rejects a cell that hides what it was not asked for, or what ran beside a means with no record; a
/// count of the arms asked for in place of those that left a record; a page of one means that
/// compares it with nothing and does not say so; a member left out without a word; and a run whose
/// host is named and whose contract is not.
#[test]
fn the_report_says_what_the_run_was_and_what_ran() {
    let asked = |harness: &str, age: &str| format!("- {harness}, invented-workflow, {age}: ");
    let text = text_of(|_| {});
    let expected = [
        asked("invented-harness", "fresh")
            + "ran: the harness alone (`none`), `eidnara`; not asked for: `keyed`, `eidnara_off`",
        asked("invented-harness", "aged")
            + "ran: `keyed`, `eidnara`; not asked for: the harness alone (`none`), `eidnara_off`",
        asked("invented-second", "fresh")
            + "ran: `eidnara`; not asked for: the harness alone (`none`), `keyed`, `eidnara_off`",
        asked("invented-second", "aged")
            + "ran: the harness alone (`none`); asked for and left no record: `eidnara`; \
               not asked for: `keyed`, `eidnara_off`",
        asked("invented-third", "fresh")
            + "asked for and left no record: `eidnara_off`; \
               not asked for: the harness alone (`none`), `keyed`, `eidnara`",
        asked("invented-third", "aged")
            + "ran: `eidnara_off`; not asked for: the harness alone (`none`), `keyed`, `eidnara`",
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
    // record, has one line and names none of them as not asked for.
    let every = text_of(|run| {
        let mut cell = run.manifest.asked[0].clone();
        cell.means = vec![MemoryMeans::Eidnara, MemoryMeans::EidnaraOff];
        run.manifest.asked[0].means = vec![MemoryMeans::None, MemoryMeans::Keyed];
        run.manifest.asked.push(cell);
    });
    let every = under(&every, "## What ran");
    let fresh = "ran: the harness alone (`none`), `eidnara`; asked for and left no record: `keyed`, \
                 `eidnara_off`";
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
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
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
        lived.stored_memories = Some(StoredMemories::Unseen("a \\| <b>\nc".to_string()));
        // An answer that never came is no answer, whether a deadline cut the task or not. One that
        // came behind the deadline is an answer, and not a correct one.
        run.records[2].rows[0].answer = None;
        run.records[2].rows[1].censored = Some(CensorReason::HardDeadlineMs);
        run.records[0].head.run = None;
        rescore(run);
    });
    // The harness's four answers of the fresh project were all correct: one is gone, one was late.
    assert!(planted.contains("| correctness | 2/4 | 2/4 |"), "{planted}");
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
    ];
    assert_eq!(fresh[4..], answers);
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
        "- tasks: 3 answered, 1 not answered",
        "- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.",
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
        "- scripted work turns: not stated",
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
        run.records[0].rows[0].censored = Some(CensorReason::MaxToolCalls);
        run.records[0].rows[1].censored = Some(CensorReason::MaxToolCalls);
        rescore(run);
    });
    let lines = [
        "- 2 of 4 tasks were stopped at `max_tool_calls`",
        "- 1 of 4 tasks was stopped at `hard_deadline_ms`",
    ];
    assert_eq!(stopped(&two_limits), lines);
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
    assert_eq!(row("correctness"), "| correctness | 3/4 | 2/4 |");
    assert_eq!(row("stale_answers"), "| stale_answers | 0/2 | 1/2 |");
    let missed = "| missed_evidence | 1/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |";
    assert_eq!(row("missed_evidence"), missed);
    assert_eq!(row("duplicate_actions"), "| duplicate_actions | 1 | 0 |");
    let tokens = "| tokens | lower_bound false, tokens_in 1100, tokens_out 28 \
                  | lower_bound true, tokens_in 1660, tokens_out 22 |";
    assert_eq!(row("tokens"), tokens);
    let upkeep = "| upkeep_tokens | lower_bound false, tokens_in 0, tokens_out 0 \
                  | lower_bound false, tokens_in 160, tokens_out 12 |";
    assert_eq!(row("upkeep_tokens"), upkeep);
    // The deadline cut the harness's call of one aged task. In the fresh project one call of the
    // harness has no output figure, and one of the product no figure at all.
    let unmetered = "| calls_missing_a_figure | harness 0, product 0 | harness 1, product 0 |";
    assert_eq!(row("calls_missing_a_figure"), unmetered);
    let fresh = under(&text, "### invented-harness, fresh");
    let unmetered = "| calls_missing_a_figure | harness 0, product 0 | harness 1, product 1 |";
    assert!(fresh.contains(&unmetered), "{fresh:?}");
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
    // The scores of an arm, its three names apart, and the count beside them, with the count of
    // unseen inputs in the row of the share that it is of.
    assert_eq!(scores.len(), 2 + 12);
    let place = |name: &str| scores.iter().position(|line| *line == row(name));
    assert_eq!(place("upkeep_tokens"), place("tokens").map(|at| at + 1));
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
    let short = text_of(|run| {
        run.isolation.retain(|record| record.case != 2);
        run.isolation.remove(1);
    });
    let cases = under(&short, "### Isolation cases");
    assert_eq!(cases[2], "| two-users | build | (1.8), (1.9) | no |");
    assert_eq!(cases[3], "| two-overlapping-teams |  | none | no |");
    assert_eq!(cases[4], "| two-organizations | build | none | yes |");
    let partial = [
        "- unauthorized_disclosures: 0 (partial: a case is short)",
        "- prohibited_retention: 3 (partial: a case is short)",
        "- duplicate_effects: 0 (partial: a case is short)",
    ];
    assert_eq!(cases[8..], partial);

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
    let other_runs: [fn(&mut ReportedRun); 9] = [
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
    assert_eq!(refused(again), ReportRefused::Isolation { case: 2 });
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
               alone (`none`), `keyed`, `eidnara_off`";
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
        program: None,
        bound_versions: None,
        probes,
    }
}

/// An invented program of the real build's daemon, and the digest that the stored manifest states as its `build`.
const PROGRAM: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const BUILD: &str = "6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e";

/// The invented run, whose every isolation record states its daemon's program and the versions it bound.
fn ran_on(build: &str, fixture: &str, versions: &[u64]) -> ReportedRun {
    let mut run = run();
    for record in &mut run.isolation {
        let program = match record.daemon {
            IsolationDaemon::Build => build,
            IsolationDaemon::Fixture => fixture,
        };
        record.program = Some(program.to_string());
        record.bound_versions = Some(versions.iter().copied().collect());
    }
    run
}

/// The member of the manifest by which `run` is refused.
fn refused_by(run: &ReportedRun) -> &'static str {
    match report_comparison(run).map(|_| "reported") {
        Err(ReportRefused::Manifest { member }) => member,
        other => panic!("{other:?}"),
    }
}

/// Rejects a step that takes the caller's word for the version, one that checks the word's form alone, and one that
/// is content where the version is among those bound.
#[test]
fn a_typed_contract_version_is_the_one_that_the_records_bound() {
    let typed = |version: Option<u64>, bound: &[u64]| {
        let mut run = ran_on(PROGRAM, BUILD, bound);
        run.manifest.contract_version = version;
        if version.is_none() {
            run.manifest.host_revision = None;
        }
        run
    };
    for (version, bound) in [(7, &[2][..]), (1, &[2]), (2, &[1, 2]), (2, &[1])] {
        let run = typed(Some(version), bound);
        assert_eq!(refused_by(&run), "contract_version", "{version} {bound:?}");
    }
    for (version, bound, line) in [
        (Some(2), &[2][..], "- contract versions bound: 2"),
        (None, &[2], "- contract versions bound: 2"),
        (None, &[1, 2], "- contract versions bound: 1, 2"),
    ] {
        let report = report_comparison(&typed(version, bound)).unwrap();
        let lines = under(&report.text, "### Isolation cases");
        assert_eq!(lines.last(), Some(&line), "{version:?} {bound:?}");
    }
}

/// Rejects a report that takes one record's word for its daemon's program, and one that holds the records of either
/// daemon to no member of the manifest or to the other's.
#[test]
fn the_records_of_a_daemon_are_of_the_one_program_that_the_manifest_names() {
    let mut two = ran_on(PROGRAM, BUILD, &[2]);
    two.isolation[6].program = Some(BUILD.to_string());
    let daemon = IsolationDaemon::Build;
    let refused = report_comparison(&two).unwrap_err();
    assert_eq!(refused, ReportRefused::IsolationPrograms { daemon });

    let mut two = ran_on(PROGRAM, BUILD, &[2]);
    let mut other = two.isolation[1].clone();
    (other.case, other.program) = (4, Some(PROGRAM.to_string()));
    two.isolation.push(other);
    let daemon = IsolationDaemon::Fixture;
    let refused = report_comparison(&two).unwrap_err();
    assert_eq!(refused, ReportRefused::IsolationPrograms { daemon });

    assert_eq!(refused_by(&ran_on(PROGRAM, PROGRAM, &[2])), "build");
    let absent = || BinaryDigest::Absent {
        reason: "an invented reason".to_string(),
    };
    let mut unbuilt = ran_on(PROGRAM, BUILD, &[2]);
    unbuilt.manifest.build = absent();
    assert_eq!(refused_by(&unbuilt), "build");

    let listing = |name: &str, digest: BinaryDigest| {
        let mut run = ran_on(PROGRAM, BUILD, &[2]);
        let name = name.to_string();
        let binaries = run.manifest.binaries.as_mut().unwrap();
        binaries.push(ComparedBinary { name, digest });
        run
    };
    let of = |sha256: &str| BinaryDigest::Present {
        sha256: sha256.to_string(),
    };
    assert_eq!(refused_by(&listing("eidnara_host", of(BUILD))), "binaries");
    assert_eq!(refused_by(&listing("eidnara_host", absent())), "binaries");
    for run in [
        listing("eidnara_host", of(PROGRAM)),
        listing("another", of(BUILD)),
    ] {
        let report = report_comparison(&run).unwrap();
        let lines = under(&report.text, "### Isolation cases");
        let programs = [
            format!("- program of the build daemon: sha256 {PROGRAM}"),
            format!("- program of the fixture daemon: sha256 {BUILD}"),
        ];
        assert_eq!(lines[lines.len() - 3..lines.len() - 1], programs);
    }
}

/// Rejects an object that names the fixture daemon's program, the typed version in the place of those bound, or no host
/// where none was typed.
#[test]
fn the_gate_object_names_the_program_the_versions_and_the_host() {
    let harnesses = json!([
        {"name": "invented-harness", "version": "0.0.1"},
        {"name": "invented-second", "version": "0.0.2"},
        {"name": "invented-third", "version": "0.0.3"},
    ]);
    let ran = |host: Option<&str>, versions: &[u64]| {
        json!({
            "program": PROGRAM,
            "bound_versions": versions,
            "host_revision": host,
            "harnesses": harnesses,
        })
    };
    let mut run = ran_on(PROGRAM, BUILD, &[2]);
    let mut gate = report_comparison(&run).unwrap().gate.unwrap();
    assert_eq!(gate["ran"], ran(Some("invented-revision"), &[2]));
    // The six members of an earlier object stand beside it as they were.
    gate.as_object_mut().unwrap().remove("ran");
    let earlier: Value = serde_json::from_str(stored!("gate.json")).unwrap();
    assert_eq!(gate, earlier);

    run.isolation[1].bound_versions = Some([1].into());
    assert_eq!(refused_by(&run), "contract_version");
    (run.manifest.host_revision, run.manifest.contract_version) = (None, None);
    let gate = report_comparison(&run).unwrap().gate.unwrap();
    assert_eq!(gate["ran"], ran(None, &[1, 2]));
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
    // The build's record leaves out a probe that the fixture daemon ran: that is no `not_run`.
    let left_out = causes_of(|run| {
        run.isolation[0].probes.remove("1.1");
    });
    assert_eq!(left_out, [case_1(&["build", "fixture"], &["1.1"])]);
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
               record: the harness alone (`none`); not asked for: `keyed`, `eidnara_off`";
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
    let ran = |program: &str, bound: &str| {
        let members = format!(r#""case":2,"program":"{program}","bound_versions":{bound}"#);
        ISOLATION[2].replacen(r#""case":2"#, &members, 1)
    };
    let record = parse_isolation_record(&ran(PROGRAM, "[1,2]")).unwrap();
    assert_eq!(record.program.as_deref(), Some(PROGRAM));
    assert_eq!(record.bound_versions, Some([1, 2].into()));
    let member = |text: &str| parse_isolation_record(text).unwrap_err().member;
    for program in ["", &PROGRAM[1..], &BUILD.to_uppercase()] {
        let refused = member(&ran(program, "[2]"));
        assert_eq!(refused.as_deref(), Some("program"), "{program}");
    }
    for bound in ["[2,1]", "[2,2]", "[-1]"] {
        assert!(parse_isolation_record(&ran(PROGRAM, bound)).is_err());
    }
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
