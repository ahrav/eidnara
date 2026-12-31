//! Outside seat h427 (explore, fields), a measurement and no test of the suite: is the verdict that a report gives a case
//! a function of the case and the provider alone, or also of the cases that ran beside it and of their order?
//!
//! Each arrangement of a directory's cases runs on a fresh scripted provider of one mode, and each case's verdict is laid
//! beside the verdict that the whole directory's run gave it in the directory's order. The arrangements: the same run
//! again, every case alone, the reverse order, seeded random orders, seeded random halves in the directory's order, the
//! shared acceptance cases' files as a set of their own, and every ordered pair of two cases. The test writes its tables
//! under the directory that `H427_OUT` names and does nothing where that variable is unset, so no lane of the repository
//! runs it.

#[allow(dead_code)]
#[path = "outside_h427/arrange.rs"]
mod arrange;
#[path = "outside_h427/planted.rs"]
mod planted;

use std::path::PathBuf;

use arrange::{Filed, Ran, Tables, Tally, by_file, filed, half, shared, shuffled};
use portable_conformance::{ScriptedProvider, fixtures_dir, fixtures_version_2_dir};

/// The scripted provider's modes, each by a name for the tables.
const MODES: [&str; 7] = [
    "new",
    "memory_only",
    "both_versions",
    "new+write",
    "both+write",
    "optional",
    "optional+write",
];

fn provider(mode: &str) -> ScriptedProvider {
    match mode {
        "new" => ScriptedProvider::new(),
        "memory_only" => ScriptedProvider::memory_only(),
        "both_versions" => ScriptedProvider::both_versions(),
        "new+write" => ScriptedProvider::new().with_write(),
        "both+write" => ScriptedProvider::both_versions().with_write(),
        "optional" => ScriptedProvider::optional_operations(),
        "optional+write" => ScriptedProvider::optional_operations().with_write(),
        other => panic!("no mode {other}"),
    }
}

/// One run of an arrangement on a fresh provider of the mode.
fn ran(mode: &str, cases: &[Filed]) -> Ran {
    let report = arrange::run_set(&mut provider(mode), cases);
    (by_file(cases, &report), report)
}

#[test]
fn a_case_keeps_its_verdict_in_every_arrangement_on_the_scripted_provider() {
    let Some(out) = std::env::var_os("H427_OUT") else {
        eprintln!("H427_OUT is unset: nothing measured");
        return;
    };
    let out = PathBuf::from(out);
    let seeds: u64 = (std::env::var("H427_SEEDS").ok())
        .map_or(20, |seeds| seeds.parse().expect("a count of seeds"));
    let release = filed(&fixtures_dir());
    let second = filed(&arrange::second_dir());
    let both: Vec<Filed> = second.iter().chain(&release).cloned().collect();
    let dirs = [
        ("fixtures", release),
        ("fixtures-version-2", second),
        ("both", both),
    ];
    let mut tables = Tables::new();
    let mut wholes = String::from(arrange::WHOLES);
    for (dir, cases) in &dirs {
        for mode in MODES {
            let whole = ran(mode, cases);
            wholes += &arrange::whole_row(dir, mode, &whole.1);
            let name = format!("scripted.whole.{dir}.{mode}.json");
            let text = serde_json::to_string_pretty(&whole.1).expect("a report encodes");
            std::fs::write(out.join(name), text).expect("the whole run's report is written");

            // The control: the same run a second time.
            let mut tally = Tally::default();
            let place = [*dir, mode, "again"];
            tables.lay(&mut tally, place, "-", &whole, &ran(mode, cases));
            tables.row(place, &tally);

            let mut tally = Tally::default();
            let place = [*dir, mode, "alone"];
            for case in cases {
                let here = ran(mode, std::slice::from_ref(case));
                tables.lay(&mut tally, place, &case.file, &whole, &here);
            }
            tables.row(place, &tally);

            let mut tally = Tally::default();
            let place = [*dir, mode, "reverse"];
            let reversed: Vec<Filed> = cases.iter().rev().cloned().collect();
            tables.lay(&mut tally, place, "-", &whole, &ran(mode, &reversed));
            tables.row(place, &tally);

            let mut tally = Tally::default();
            let place = [*dir, mode, "shuffle"];
            for seed in 1..=seeds {
                let here = ran(mode, &shuffled(cases, seed));
                tables.lay(&mut tally, place, &format!("seed {seed}"), &whole, &here);
            }
            tables.row(place, &tally);

            let mut tally = Tally::default();
            let place = [*dir, mode, "half"];
            for seed in 1..=seeds {
                let here = ran(mode, &half(cases, seed));
                tables.lay(&mut tally, place, &format!("seed {seed}"), &whole, &here);
            }
            tables.row(place, &tally);

            let mut tally = Tally::default();
            let place = [*dir, mode, "shared"];
            tables.lay(&mut tally, place, "-", &whole, &ran(mode, &shared(cases)));
            tables.row(place, &tally);

            if *dir != "both" {
                let mut tally = Tally::default();
                let place = [*dir, mode, "pair"];
                for first in cases {
                    for then in cases.iter().filter(|then| then.file != first.file) {
                        let here = ran(mode, &[first.clone(), then.clone()]);
                        let detail = format!("{} > {}", first.file, then.file);
                        tables.lay(&mut tally, place, &detail, &whole, &here);
                    }
                }
                tables.row(place, &tally);
            }
        }
    }
    std::fs::write(out.join("scripted-wholes.tsv"), wholes).expect("the whole runs' table");
    std::fs::write(out.join("scripted-table.tsv"), tables.table).expect("the table");
    std::fs::write(out.join("scripted-diffs.tsv"), tables.diffs).expect("the differing verdicts");
}

/// The arrangements on the pinned build of release 1, which binds version 1 alone: each run unpacks the build under a
/// data root of its own in the temporary directory and starts one daemon there. `H427_PHASE=pinned` runs it.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_case_keeps_its_verdict_in_every_arrangement_on_the_pinned_build() {
    use std::os::unix::fs::DirBuilderExt as _;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    use arrange::{Once, arrangements, laid, number, pooled};
    use portable_conformance::{BuildProvider, ThroughProgram};

    let out = std::env::var_os("H427_OUT").map(PathBuf::from);
    let Some(out) = out.filter(|_| std::env::var("H427_PHASE").as_deref() == Ok("pinned")) else {
        return;
    };
    let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let repository = std::fs::canonicalize(repository).expect("the repository's root");
    let made = AtomicUsize::new(0);
    let once = |cases: &[Filed]| {
        let began = Instant::now();
        let number = made.fetch_add(1, Ordering::SeqCst);
        let name = format!("h427-pin-{}-{number}", std::process::id());
        let data = std::env::temp_dir().join(name);
        (std::fs::DirBuilder::new().mode(0o700))
            .create(&data)
            .expect("a data root of the run's own");
        let provider = BuildProvider::from_release(&repository, &data).expect("the pinned build");
        // `H427_THROUGH=program` puts `env` between the suite and the build, a program in a client's place that hands
        // every line on unchanged.
        let (report, mut provider) = if std::env::var("H427_THROUGH").as_deref() == Ok("program") {
            let program = vec!["env".into()];
            let mut road = ThroughProgram::new(provider, program, Vec::new(), data.clone());
            let report = arrange::run_set(&mut road, cases);
            (report, road.into_inner().expect("each program ends"))
        } else {
            let mut provider = provider;
            (arrange::run_set(&mut provider, cases), provider)
        };
        let run = began.elapsed();
        let left = provider.stop().err().map(|error| format!("{error:?}"));
        drop(provider);
        if left.is_none() {
            std::fs::remove_dir_all(&data).expect("the data root goes");
        }
        Once {
            report,
            run,
            total: began.elapsed(),
            left,
        }
    };
    let seeds = number("H427_SEEDS", 5) as u64;
    let workers = number("H427_WORKERS", 12);
    let mut tables = Tables::new();
    let mut wholes = String::from(arrange::WHOLES);
    let mut notes = String::from(arrange::NOTES);
    let dirs = [
        ("fixtures", filed(&fixtures_dir())),
        ("fixtures-version-2", filed(&arrange::second_dir())),
    ];
    for (dir, cases) in dirs {
        let jobs = arrangements(&cases, seeds);
        let sets: Vec<Vec<Filed>> = jobs.iter().map(|(_, _, cases)| cases.clone()).collect();
        let (ran, _) = pooled(&sets, workers, once);
        let place = [dir, "pinned build"];
        let whole = laid(&out, &mut tables, &mut notes, place, &jobs, &ran);
        wholes += &arrange::whole_row(dir, "pinned build", &whole.1);
        std::fs::write(out.join("pinned-wholes.tsv"), &wholes).expect("the whole runs' table");
        std::fs::write(out.join("pinned-table.tsv"), &tables.table).expect("the table");
        std::fs::write(out.join("pinned-diffs.tsv"), &tables.diffs)
            .expect("the differing verdicts");
        std::fs::write(out.join("pinned-runs.tsv"), &notes).expect("the runs");
    }
}

/// The arrangements over two planted faults that no single binding shows, on the scripted provider that serves every
/// case: how many cases each arrangement fails, and how many verdicts are not the whole run's. `H427_PHASE=planted`.
#[test]
fn a_fault_between_two_bindings_by_the_arrangement_that_shows_it() {
    use planted::{Fault, Planted};

    let out = std::env::var_os("H427_OUT").map(PathBuf::from);
    let Some(out) = out.filter(|_| std::env::var("H427_PHASE").as_deref() == Ok("planted")) else {
        return;
    };
    let seeds: u64 = arrange::number("H427_SEEDS", 20) as u64;
    let release = filed(&fixtures_dir());
    let second = filed(&fixtures_version_2_dir());
    let dirs = [("fixtures", release), ("fixtures-version-2", second)];
    let mut table = String::from(
        "fault\tdir\tarrangement\truns\truns_that_passed\tcases\tfailed\tfailed_least\tfailed_most\tverdicts_not_as_in_the_whole_run\n",
    );
    let mut bytes = String::from("fault\tdir\tthe_whole_run_twice\tverdicts_whose_bytes_differ\n");
    let mut failures = String::from("fault\tdir\tarrangement\tdetail\tfile\tverdict\n");
    for fault in [
        Fault::HandlesByStore,
        Fault::ListsWhatBindAllows,
        Fault::BindsTheLowerVersion,
        Fault::ListsWriteUnderVersion2Alone,
        Fault::HandleByPrincipal,
        Fault::WorkIdsByStore,
        Fault::OneWorkId,
        Fault::ClassWhereOneSource,
    ] {
        for (dir, cases) in &dirs {
            let ran = |cases: &[Filed]| -> Ran {
                let inner = ScriptedProvider::optional_operations().with_write();
                let report = arrange::run_set(&mut Planted::new(inner, fault), cases);
                (by_file(cases, &report), report)
            };
            let whole = ran(cases);
            // The same run a second time, byte for byte: a reason that prints a set can stand in two orders.
            let again = ran(cases);
            let tag = fault.name().replace(' ', "-");
            let text = |report| serde_json::to_string_pretty(report).expect("a report encodes");
            let differing = (whole.0.iter())
                .filter(|(file, verdict)| again.0[*file] != **verdict)
                .count();
            let same = text(&whole.1) == text(&again.1);
            let word = if same {
                "the same bytes"
            } else {
                "other bytes"
            };
            bytes += &format!("{}\t{dir}\t{word}\t{differing}\n", fault.name());
            std::fs::write(
                out.join(format!("planted.{tag}.{dir}.whole.json")),
                text(&whole.1),
            )
            .expect("the whole run's report");
            if !same {
                std::fs::write(
                    out.join(format!("planted.{tag}.{dir}.whole-again.json")),
                    text(&again.1),
                )
                .expect("the second run's report");
            }
            let mut jobs: Vec<(&str, String, Vec<Filed>)> = vec![
                ("whole", "-".into(), cases.clone()),
                ("reverse", "-".into(), cases.iter().rev().cloned().collect()),
            ];
            for seed in 1..=seeds {
                jobs.push(("shuffle", format!("seed {seed}"), shuffled(cases, seed)));
            }
            for seed in 1..=seeds {
                jobs.push(("half", format!("seed {seed}"), half(cases, seed)));
            }
            jobs.push(("shared", "-".into(), shared(cases)));
            for case in cases {
                jobs.push(("alone", case.file.clone(), vec![case.clone()]));
            }
            let mut at = "";
            let mut sums = [0usize; 7];
            let mut flush = |at: &str, sums: &mut [usize; 7]| {
                if !at.is_empty() {
                    let [runs, cases, failed, least, most, differ, passed] = *sums;
                    table += &format!(
                        "{}\t{dir}\t{at}\t{runs}\t{passed}\t{cases}\t{failed}\t{least}\t{most}\t{differ}\n",
                        fault.name()
                    );
                }
                *sums = [0, 0, 0, usize::MAX, 0, 0, 0];
            };
            for (arrangement, detail, set) in &jobs {
                if *arrangement != at {
                    flush(at, &mut sums);
                    at = arrangement;
                }
                let here = ran(set);
                let failed = arrange::count(&here.1, "fail");
                // By the verdict's word and what a case not served lacked: a failure's reason can print a set in any order.
                let kind = |verdict: &str| {
                    let verdict: serde_json::Value =
                        serde_json::from_str(verdict).expect("a verdict");
                    format!("{} {}", verdict["result"], verdict["capability"])
                };
                let differ = (here.0.iter())
                    .filter(|(file, verdict)| kind(&whole.0[*file]) != kind(verdict))
                    .count();
                sums[0] += 1;
                sums[1] += set.len();
                sums[2] += failed;
                sums[3] = sums[3].min(failed);
                sums[4] = sums[4].max(failed);
                sums[5] += differ;
                sums[6] += usize::from(here.1.passed);
                let listed = matches!(*arrangement, "whole" | "reverse" | "alone" | "shared");
                for (file, verdict) in here
                    .0
                    .iter()
                    .filter(|(_, verdict)| verdict.contains("\"fail\""))
                {
                    if listed {
                        failures += &format!(
                            "{}\t{dir}\t{arrangement}\t{detail}\t{file}\t{verdict}\n",
                            fault.name()
                        );
                    }
                }
            }
            flush(at, &mut sums);
        }
    }
    std::fs::write(out.join("planted-table.tsv"), table).expect("the table");
    std::fs::write(out.join("planted-bytes.tsv"), bytes).expect("the table of the run twice");
    std::fs::write(out.join("planted-failures.tsv"), failures).expect("the failed cases");
}

/// Each file as the run's case number 9, 99, 999 and 1,023, behind that many copies of a case that passes, on each mode
/// of the scripted provider: its verdict beside the one it has as the run's only case. The suite writes a case's number
/// into its workspace ids and counts the run's requests into its request ids. `H427_PHASE=position`.
#[test]
fn a_case_keeps_its_verdict_at_every_place_of_a_run_on_the_scripted_provider() {
    use arrange::{last_verdict, placed};

    let out = std::env::var_os("H427_OUT").map(PathBuf::from);
    let Some(out) = out.filter(|_| std::env::var("H427_PHASE").as_deref() == Ok("position")) else {
        return;
    };
    let release = filed(&fixtures_dir());
    let padding = release
        .iter()
        .find(|case| case.file == "bind-accepted.json");
    let padding = padding.expect("the padding's file").clone();
    let dirs = [
        ("fixtures", release),
        ("fixtures-version-2", filed(&fixtures_version_2_dir())),
    ];
    let mut table = String::from(arrange::PLACES);
    for mode in MODES {
        for (dir, cases) in &dirs {
            let at = |file: &Filed, place: usize| {
                let set = placed(&padding, file, place);
                last_verdict(&arrange::run_set(&mut provider(mode), &set))
            };
            let alone: Vec<String> = cases.iter().map(|file| at(file, 0).0).collect();
            for place in [9, 99, 999, 1023] {
                let ran: Vec<(String, bool)> = cases.iter().map(|file| at(file, place)).collect();
                let differ = (ran.iter().zip(&alone))
                    .filter(|((verdict, _), alone)| verdict != *alone)
                    .count();
                let unpadded = ran.iter().filter(|(_, padded)| !padded).count();
                table += &format!(
                    "{dir}\t{mode}\t{place}\t{}\t{differ}\t{unpadded}\n",
                    cases.len()
                );
            }
        }
    }
    std::fs::write(out.join("scripted-places.tsv"), table).expect("the table of places");
}

/// The prototype's first half, held without `H427_OUT`: under `run_asking` each of version 2's files has, as a run's
/// only case on a provider of version 1 alone, the verdict of the directory's run, and the directory's report is the one
/// `run` writes. Under `run` the six files that send a request of version 2 and hold no Bind of version 2 alone, named
/// here from a reading of the files, fail alone. Rejects a `run_asking` that never asks, and one that asks in every run.
#[test]
fn run_asking_gives_a_file_alone_the_verdict_of_the_directorys_run() {
    use arrange::cases_of;
    use portable_conformance::{run, run_asking};

    let host = arrange::HOST_REVISION;
    let files = filed(&fixtures_version_2_dir());
    let cases = cases_of(&files);
    let unbound = [
        "capture-on-version-1.json",
        "end-denied.json",
        "reach-denied.json",
        "version-1-binding.json",
        "write-before-bind.json",
        "write-on-version-1.json",
    ];
    for make in [ScriptedProvider::new, ScriptedProvider::memory_only] {
        let whole = run_asking(&mut make(), &cases, host);
        assert_eq!(whole, run(&mut make(), &cases, host));
        let mut moved = Vec::new();
        for (file, in_directory) in files.iter().zip(&whole.cases) {
            let one = std::slice::from_ref(&file.case);
            let alone = run_asking(&mut make(), one, host);
            assert_eq!(alone.cases[0], *in_directory, "{}", file.file);
            if run(&mut make(), one, host).cases[0] != *in_directory {
                moved.push(file.file.as_str());
            }
        }
        assert_eq!(moved, unbound);
    }
    // A provider that serves version 2 is asked nothing: a file that fails there for a fault of the provider stays failed.
    let faulty = || {
        let inner = ScriptedProvider::optional_operations().with_write();
        planted::Planted::new(inner, planted::Fault::BindsTheLowerVersion)
    };
    let failed = |report: &portable_conformance::Report| arrange::count(report, "fail");
    assert_eq!(failed(&run_asking(&mut faulty(), &cases, host)), 2);
    assert_eq!(failed(&run(&mut faulty(), &cases, host)), 2);
}

/// The prototype's second half: a build whose handles are numbered anew in each store breaks a rule between two cases.
/// Under `run` the cases that fail are those behind the first, so another order fails other cases; under `run_asking` no
/// case fails in either order, the run fails, and the report names both cases of each pair under the rule. Rejects a
/// `between` that fails the later case, one that lets the run pass, and one that names a case beside itself.
#[test]
fn run_asking_lays_a_rule_between_two_cases_on_the_run_and_names_both() {
    use arrange::{cases_of, count};
    use planted::{Fault, Planted};
    use portable_conformance::{run, run_asking};

    let host = arrange::HOST_REVISION;
    let forward = cases_of(&filed(&fixtures_dir()));
    let reversed: Vec<_> = forward.iter().rev().cloned().collect();
    let faulty = || {
        let inner = ScriptedProvider::optional_operations().with_write();
        Planted::new(inner, Fault::HandlesByStore)
    };
    let failed = |report: &portable_conformance::Report| {
        let names = (report.cases.iter())
            .filter(|case| {
                serde_json::to_value(&case.result).expect("a verdict")["result"] == "fail"
            })
            .map(|case| case.name.clone());
        names.collect::<std::collections::BTreeSet<String>>()
    };
    let today = [&forward, &reversed].map(|order| failed(&run(&mut faulty(), order, host)));
    assert!(!today[0].is_empty() && today[0] != today[1], "{today:?}");
    for order in [&forward, &reversed] {
        let report = run_asking(&mut faulty(), order, host);
        assert_eq!(count(&report, "fail"), 0, "{report:?}");
        assert!(!report.passed && !report.across_cases.is_empty());
        for pair in &report.across_cases {
            assert_ne!(pair.first, pair.later);
            assert_eq!(
                pair.rule,
                "the binding's handle is one an earlier Bind of the run issued"
            );
        }
    }
    // One case alone holds no second case, so the run passes: no rule between two cases can show in it.
    let alone = run_asking(&mut faulty(), &forward[..1], host);
    assert!(alone.passed && alone.across_cases.is_empty(), "{alone:?}");
}

/// The property that the two holes taught: under `run_asking`, over each of the five planted faults, a file has one
/// verdict in the directory's order, in the reverse order and as a run's only case, by its word and by what a case not
/// served lacked. Rejects a `run_asking` that lays a break inside one case on the run where another case drew the
/// run's first answer: a handle that a case drew twice, and two bindings of one case that are listed differently.
#[test]
fn run_asking_gives_a_file_one_verdict_in_every_company_under_each_planted_fault() {
    use arrange::cases_of;
    use planted::{Fault, Planted};
    use portable_conformance::{Report, run_asking};

    let host = arrange::HOST_REVISION;
    let kinds = |report: &Report| -> Vec<(String, String)> {
        let kind = |case: &portable_conformance::CaseReport| {
            let verdict = serde_json::to_value(&case.result).expect("a verdict encodes");
            format!("{} {}", verdict["result"], verdict["capability"])
        };
        let mut kinds: Vec<_> = (report.cases.iter())
            .map(|case| (case.name.clone(), kind(case)))
            .collect();
        kinds.sort();
        kinds
    };
    for fault in [
        Fault::HandlesByStore,
        Fault::ListsWhatBindAllows,
        Fault::BindsTheLowerVersion,
        Fault::ListsWriteUnderVersion2Alone,
        Fault::HandleByPrincipal,
        Fault::WorkIdsByStore,
        Fault::OneWorkId,
        Fault::ClassWhereOneSource,
    ] {
        let faulty = || {
            let inner = ScriptedProvider::optional_operations().with_write();
            Planted::new(inner, fault)
        };
        for dir in [fixtures_dir(), fixtures_version_2_dir()] {
            let forward = cases_of(&filed(&dir));
            let reversed: Vec<_> = forward.iter().rev().cloned().collect();
            let whole = kinds(&run_asking(&mut faulty(), &forward, host));
            assert_eq!(
                kinds(&run_asking(&mut faulty(), &reversed, host)),
                whole,
                "{fault:?}"
            );
            let mut alone: Vec<(String, String)> = (forward.iter())
                .flat_map(|case| {
                    kinds(&run_asking(&mut faulty(), std::slice::from_ref(case), host))
                })
                .collect();
            alone.sort();
            assert_eq!(alone, whole, "{fault:?}");
        }
    }
}

/// The two safeguards of the prototype's question. A run in which no failed case needs to know sends no call more than
/// `run`: the same stores opened and the same Binds sent, over the whole of version 2's directory on a provider that
/// serves it. A run in which one does sends one store and one Bind more, and the case is then not served. And only a
/// checked `unsupported_version` refusal is heard: where the build's refusal lists the offered version itself, or lists
/// none, the case stays failed. Rejects a `run_asking` that asks in every run, and one that takes any refusal's word.
#[test]
fn run_asking_asks_once_where_a_failed_case_needs_to_know_and_hears_a_checked_refusal_alone() {
    use arrange::cases_of;
    use planted::{Fault, Planted};
    use portable_conformance::{Report, run, run_asking};

    let host = arrange::HOST_REVISION;
    let files = filed(&fixtures_version_2_dir());
    let cases = cases_of(&files);
    let calls = |run_it: fn(
        &mut dyn portable_conformance::Provider,
        &[portable_conformance::Case],
        &str,
    ) -> Report,
                 inner: ScriptedProvider,
                 fault: Fault,
                 cases: &[portable_conformance::Case]| {
        let mut provider = Planted::new(inner, fault);
        let report = run_it(&mut provider, cases, host);
        (report, provider.opens, provider.binds)
    };
    let serving = || ScriptedProvider::optional_operations().with_write();
    let (today, opens, binds) = calls(run, serving(), Fault::None, &cases);
    let (asking, opens_asking, binds_asking) = calls(run_asking, serving(), Fault::None, &cases);
    assert_eq!(
        (&asking, opens_asking, binds_asking),
        (&today, opens, binds)
    );
    assert_eq!(opens, cases.len());

    let end_denied = files.iter().find(|file| file.file == "end-denied.json");
    let alone = std::slice::from_ref(&end_denied.expect("the file").case);
    let word = |report: &Report| serde_json::to_value(&report.cases[0].result).expect("a verdict");
    let (today, opens, binds) = calls(run, ScriptedProvider::new(), Fault::None, alone);
    assert_eq!(word(&today)["result"], "fail");
    let (asking, opens_asking, binds_asking) =
        calls(run_asking, ScriptedProvider::new(), Fault::None, alone);
    assert_eq!(
        word(&asking),
        serde_json::json!({"result": "not_served", "capability": {"version": 2}})
    );
    assert_eq!((opens_asking, binds_asking), (opens + 1, binds + 1));

    for fault in [Fault::ListsTheOfferedVersion, Fault::ListsNoVersion] {
        let (asking, opens_asking, binds_asking) =
            calls(run_asking, ScriptedProvider::new(), fault, alone);
        assert_eq!(word(&asking)["result"], "fail", "{fault:?}");
        assert_eq!(
            (opens_asking, binds_asking),
            (opens + 1, binds + 1),
            "{fault:?}"
        );
    }
}

/// The arrangements through the crate's two wrapper providers, a client of the contract crate (`ThroughClient`, which
/// carries version 1's cases) and a program in a client's place (`ThroughProgram` with `env`): the eight planted faults
/// on the scripted provider that serves every case, and, for the question about versions, version 2's directory on the
/// scripted provider of version 1 alone. Each job in a thread of its own; `H427_PHASE=wrappers`.
#[cfg(unix)]
#[test]
fn the_arrangements_through_a_client_and_through_a_program() {
    use std::os::unix::fs::DirBuilderExt as _;

    use planted::{Fault, Planted};
    use portable_conformance::{Report, ThroughClient, ThroughProgram};

    let out = std::env::var_os("H427_OUT").map(PathBuf::from);
    let Some(out) = out.filter(|_| std::env::var("H427_PHASE").as_deref() == Ok("wrappers")) else {
        return;
    };
    let seeds = arrange::number("H427_SEEDS", 2) as u64;
    let release = filed(&fixtures_dir());
    let second = filed(&fixtures_version_2_dir());
    let faults = [
        Fault::HandlesByStore,
        Fault::ListsWhatBindAllows,
        Fault::BindsTheLowerVersion,
        Fault::ListsWriteUnderVersion2Alone,
        Fault::HandleByPrincipal,
        Fault::WorkIdsByStore,
        Fault::OneWorkId,
        Fault::ClassWhereOneSource,
    ];
    // A job: the wrapper, whether the scripted provider serves every case or version 1 alone, the fault, the directory.
    let mut jobs: Vec<(&str, bool, Fault, &str, &Vec<Filed>)> = Vec::new();
    for fault in faults {
        jobs.push(("client", true, fault, "fixtures", &release));
        jobs.push(("program", true, fault, "fixtures", &release));
        jobs.push(("program", true, fault, "fixtures-version-2", &second));
    }
    for wrapper in ["client", "program"] {
        jobs.push((wrapper, false, Fault::None, "fixtures-version-2", &second));
    }
    let through =
        |wrapper: &str, serves_all: bool, fault: Fault, scratch: &PathBuf, cases: &[Filed]| {
            let inner = if serves_all {
                ScriptedProvider::optional_operations().with_write()
            } else {
                ScriptedProvider::new()
            };
            let inner = Planted::new(inner, fault);
            let (report, ended): (Report, Option<String>) = if wrapper == "client" {
                let mut road = ThroughClient::new(inner, portable_contract::Client::new);
                (arrange::run_set(&mut road, cases), None)
            } else {
                let program = vec!["env".into()];
                let mut road = ThroughProgram::new(inner, program, Vec::new(), scratch.clone());
                let report = arrange::run_set(&mut road, cases);
                (
                    report,
                    road.into_inner().err().map(|error| format!("{error:?}")),
                )
            };
            (by_file(cases, &report), report, ended)
        };
    let kind = |verdict: &str| {
        let verdict: serde_json::Value = serde_json::from_str(verdict).expect("a verdict");
        format!("{} {}", verdict["result"], verdict["capability"])
    };
    let rows: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = (jobs.iter().enumerate())
            .map(|(number, (wrapper, serves_all, fault, dir, cases))| {
                let (through, kind) = (&through, &kind);
                scope.spawn(move || {
                    let name = format!("h427-road-{}-{number}", std::process::id());
                    let scratch = std::env::temp_dir().join(name);
                    (std::fs::DirBuilder::new().mode(0o700))
                        .create(&scratch)
                        .expect("a scratch directory of the job's own");
                    let mut sets: Vec<(&str, Vec<Filed>)> = vec![
                        ("whole", (*cases).clone()),
                        ("reverse", cases.iter().rev().cloned().collect()),
                    ];
                    for seed in 1..=seeds {
                        sets.push(("shuffle", shuffled(cases, seed)));
                    }
                    for case in cases.iter() {
                        sets.push(("alone", vec![case.clone()]));
                    }
                    let whole = through(wrapper, *serves_all, *fault, &scratch, cases);
                    let mut rows = String::new();
                    let mut at = "";
                    let mut sums = [0usize; 6];
                    for (arrangement, set) in &sets {
                        if *arrangement != at {
                            if !at.is_empty() {
                                let [runs, cases, failed, differ, passed, unended] = sums;
                                rows += &format!(
                                    "{wrapper}\t{}\t{}\t{dir}\t{at}\t{runs}\t{passed}\t{cases}\t{failed}\t{differ}\t{unended}\n",
                                    if *serves_all { "serves every case" } else { "version 1 alone" },
                                    fault.name()
                                );
                            }
                            at = arrangement;
                            sums = [0; 6];
                        }
                        let here = through(wrapper, *serves_all, *fault, &scratch, set);
                        sums[0] += 1;
                        sums[1] += set.len();
                        sums[2] += arrange::count(&here.1, "fail");
                        sums[3] += (here.0.iter())
                            .filter(|(file, verdict)| kind(&whole.0[*file]) != kind(verdict))
                            .count();
                        sums[4] += usize::from(here.1.passed);
                        sums[5] += usize::from(here.2.is_some());
                    }
                    let [runs, cases, failed, differ, passed, unended] = sums;
                    rows += &format!(
                        "{wrapper}\t{}\t{}\t{dir}\t{at}\t{runs}\t{passed}\t{cases}\t{failed}\t{differ}\t{unended}\n",
                        if *serves_all { "serves every case" } else { "version 1 alone" },
                        fault.name()
                    );
                    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
                    rows
                })
            })
            .collect();
        (handles.into_iter())
            .map(|handle| handle.join().expect("a job"))
            .collect()
    });
    let head = "wrapper\tprovider\tfault\tdir\tarrangement\truns\truns_that_passed\tcases\tfailed\tverdicts_not_as_in_the_whole_run\truns_whose_program_did_not_end\n";
    std::fs::write(
        out.join("wrappers-table.tsv"),
        format!("{head}{}", rows.concat()),
    )
    .expect("the table");
}
