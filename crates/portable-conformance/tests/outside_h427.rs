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

use std::path::PathBuf;

use arrange::{Filed, Ran, Tables, Tally, by_file, cases_of, filed, half, shared, shuffled};
use portable_conformance::{ScriptedProvider, fixtures_dir, fixtures_version_2_dir, run};

const HOST_REVISION: &str = "outside-h427";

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
    let report = run(&mut provider(mode), &cases_of(cases), HOST_REVISION);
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
    let second = filed(&fixtures_version_2_dir());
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
    use portable_conformance::BuildProvider;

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
        let mut provider =
            BuildProvider::from_release(&repository, &data).expect("the pinned build");
        let report = run(&mut provider, &cases_of(cases), HOST_REVISION);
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
        ("fixtures-version-2", filed(&fixtures_version_2_dir())),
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
