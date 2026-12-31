//! Outside seat h427 (explore, fields), a measurement and no test of the product: the arrangements of
//! `portable-conformance/tests/outside_h427.rs` on a real build, this crate's own `eidnara-host` with a development
//! payload, as `portable_build.rs` starts it, and the wall time of a directory's run in one piece and in shards.
//!
//! A run in one piece starts one daemon and runs every case on it, each in workspaces of its own, so the cases of a run
//! share a daemon and a store. Each test writes its tables under the directory that `H427_OUT` names and does nothing where
//! that variable is unset, so no lane of the repository runs it. Name a prebuilt test seeder with
//! `EIDNARA_TEST_SEEDER_BIN`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../../portable-conformance/tests/outside_h427/arrange.rs"]
mod arrange;
#[path = "support/cargo_build.rs"]
mod cargo_build;
#[allow(dead_code)]
#[path = "support/gateway_process.rs"]
mod gateway_process;

use std::collections::BTreeMap;
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use arrange::{Filed, Once, Tables, arrangements, by_file, filed, laid, number, pooled, seconds};
use gateway_process::{private_dir, seeding_launcher};
use portable_conformance::{BuildProvider, Launch, fixtures_dir, fixtures_version_2_dir};
use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// A data root, a development payload and the launch of this crate's binary over it, with the test seeder in the place
/// of its seeding mode, as `portable_build.rs` makes them. The launch names a configuration directory of the run's own.
struct Build {
    scratch: tempfile::TempDir,
    launcher: PathBuf,
}

fn write_program(path: &Path, text: &str) {
    let mut file = (std::fs::OpenOptions::new().write(true).create_new(true))
        .mode(0o700)
        .open(path)
        .expect("a new program");
    file.write_all(text.as_bytes()).expect("the program's text");
}

impl Build {
    fn new() -> Self {
        let scratch = private_dir();
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        write_program(&payload.join("bin/tool"), "#dev-binary-bytes");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        for name in ["data", "config"] {
            (std::fs::DirBuilder::new().mode(0o700))
                .create(scratch.path().join(name))
                .expect("a directory of the run's own");
        }
        let launcher = seeding_launcher(scratch.path());
        Self { scratch, launcher }
    }

    fn provider(&self) -> BuildProvider {
        let payload = self.scratch.path().join("payload");
        let config = self.scratch.path().join("config");
        let launch = Launch {
            launcher: self.launcher.clone(),
            start_args: vec!["--payload-dir".into(), payload.into_os_string()],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
                ("XDG_CONFIG_HOME".into(), config.into_os_string()),
            ],
        };
        BuildProvider::new(launch, &self.scratch.path().join("data")).expect("the provider")
    }

    /// The lifecycle state `status` reads under the data root.
    fn state(&self) -> String {
        let output = Command::new(BIN)
            .arg("status")
            .env_clear()
            .env("XDG_DATA_HOME", self.scratch.path().join("data"))
            .output()
            .expect("status runs");
        let value: Value = serde_json::from_slice(&output.stdout).expect("status prints JSON");
        value["state"].as_str().expect("a state").to_owned()
    }
}

/// One run of `cases` on a real build of its own.
fn once(cases: &[Filed]) -> Once {
    let began = Instant::now();
    let build = Build::new();
    let mut provider = build.provider();
    let report = arrange::run_set(&mut provider, cases);
    let run = began.elapsed();
    let stopped = provider.stop().err().map(|error| format!("{error:?}"));
    let total = began.elapsed();
    let state = build.state();
    let left =
        stopped.or_else(|| (state != "stopped").then(|| format!("the daemon reads {state}")));
    Once {
        report,
        run,
        total,
        left,
    }
}

fn out(phase: &str) -> Option<PathBuf> {
    let out = std::env::var_os("H427_OUT").map(PathBuf::from);
    if out.is_none() {
        eprintln!("H427_OUT is unset: nothing measured");
    }
    out.filter(|_| std::env::var("H427_PHASE").as_deref() == Ok(phase))
}

fn dirs() -> [(&'static str, Vec<Filed>); 2] {
    [
        ("fixtures", filed(&fixtures_dir())),
        ("fixtures-version-2", filed(&fixtures_version_2_dir())),
    ]
}

/// The verdicts of several runs that together ran each case once, as one map.
fn merged(jobs: &[Vec<Filed>], ran: &[Once]) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    for (cases, one) in jobs.iter().zip(ran) {
        all.extend(by_file(cases, &one.report));
    }
    all
}

/// The wall time of a directory's run in one piece, with one case a shard and in shards of `H427_CHUNK` cases, each
/// `H427_ROUNDS` times, and how many verdicts of each run are not those of the first run in one piece.
#[test]
fn the_time_of_a_directory_in_one_piece_and_in_shards_on_a_real_build() {
    let Some(out) = out("time") else { return };
    let rounds = number("H427_ROUNDS", 3);
    let workers = number("H427_WORKERS", 32);
    let chunk = number("H427_CHUNK", 8);
    let mut table = String::from(
        "dir\tarrangement\tround\tjobs\tworkers\twall_s\tsum_of_runs_s\tverdicts_not_as_in_piece_1\tmerged_report_and_piece_1\tleft\n",
    );
    for (dir, cases) in dirs() {
        let mut first: Option<BTreeMap<String, String>> = None;
        let mut piece: Option<String> = None;
        let pieces: [(&str, Vec<Vec<Filed>>, usize); 3] = [
            ("one piece", vec![cases.clone()], 1),
            (
                "one case a shard",
                cases.iter().map(|case| vec![case.clone()]).collect(),
                workers,
            ),
            (
                "shards of several",
                cases.chunks(chunk).map(<[Filed]>::to_vec).collect(),
                workers,
            ),
        ];
        for (arrangement, jobs, workers) in &pieces {
            for round in 1..=rounds {
                let (ran, wall) = pooled(jobs, *workers, once);
                let verdicts = merged(jobs, &ran);
                let whole = first.get_or_insert_with(|| verdicts.clone());
                let merged = arrange::merged_report(&ran);
                let text = serde_json::to_string_pretty(&merged).expect("a report encodes");
                let name = format!(
                    "real.time.{dir}.{}.round-{round}.json",
                    arrangement.replace(' ', "-")
                );
                std::fs::write(out.join(name), &text).expect("the merged report");
                let same = if piece.get_or_insert_with(|| text.clone()) == &text {
                    "the same bytes"
                } else {
                    "other bytes"
                };
                let differ = (verdicts.iter())
                    .filter(|(file, verdict)| whole[*file] != **verdict)
                    .count();
                let sum: Duration = ran.iter().map(|one| one.total).sum();
                let left: Vec<&str> = ran.iter().filter_map(|one| one.left.as_deref()).collect();
                table += &format!(
                    "{dir}\t{arrangement}\t{round}\t{}\t{}\t{}\t{}\t{differ}\t{same}\t{}\n",
                    jobs.len(),
                    workers.min(&jobs.len()),
                    seconds(wall),
                    seconds(sum),
                    left.join(" | "),
                );
                std::fs::write(out.join("real-times.tsv"), &table).expect("the table of times");
            }
        }
    }
}

/// Every arrangement of each directory on a real build of its own, `H427_WORKERS` runs at a time, each case's verdict
/// beside the one that the whole directory's run gave it.
#[test]
fn a_case_keeps_its_verdict_in_every_arrangement_on_a_real_build() {
    let Some(out) = out("arrange") else { return };
    let seeds = number("H427_SEEDS", 5) as u64;
    let workers = number("H427_WORKERS", 12);
    let mut tables = Tables::new();
    let mut wholes = String::from(arrange::WHOLES);
    let mut notes = String::from(arrange::NOTES);
    for (dir, cases) in dirs() {
        let jobs = arrangements(&cases, seeds);
        let sets: Vec<Vec<Filed>> = jobs.iter().map(|(_, _, cases)| cases.clone()).collect();
        let (ran, _) = pooled(&sets, workers, once);
        let place = [dir, "real build"];
        let whole = laid(&out, &mut tables, &mut notes, place, &jobs, &ran);
        wholes += &arrange::whole_row(dir, "real build", &whole.1);
        std::fs::write(out.join("real-wholes.tsv"), &wholes).expect("the whole runs' table");
        std::fs::write(out.join("real-table.tsv"), &tables.table).expect("the table");
        std::fs::write(out.join("real-diffs.tsv"), &tables.diffs).expect("the differing verdicts");
        std::fs::write(out.join("real-runs.tsv"), &notes).expect("the runs");
    }
}

/// A launcher in front of `launcher` that writes one line for each `workspace` command it hands on: the seconds at its
/// start and at its end, its status, its arguments and what it printed.
fn tracing_launcher(directory: &Path, launcher: &Path, trace: &Path) -> PathBuf {
    let word = |path: &Path| gateway_process::shell_word(path.to_str().expect("a UTF-8 path"));
    let (launcher, trace) = (word(launcher), word(trace));
    let text = format!(
        "#!/bin/sh\n# outside seat h427: a trace of the operator's commands\nif [ \"$1\" = workspace ]; then\n  began=$(date +%s.%N)\n  said=$({launcher} \"$@\")\n  status=$?\n  printf '%s\\n' \"$said\"\n  printf '%s\\t%s\\t%s\\t%s\\t%s\\n' \"$began\" \"$(date +%s.%N)\" \"$status\" \"$*\" \"$said\" >> {trace}\n  exit $status\nfi\nexec {launcher} \"$@\"\n"
    );
    let written = directory.join("tracing-launcher.sh");
    std::fs::write(&written, text).expect("the launcher's text");
    let made = directory.join("tracing-launcher");
    let installed = (Command::new("install").args(["-T", "-m", "700"]))
        .args([&written, &made])
        .status();
    assert!(installed.expect("`install` runs").success());
    made
}

/// The operator's commands of the case files that `H427_TRACE_FILES` names (comma-separated, of version 2's directory),
/// each file alone on a real build of its own: what each command answered and when.
#[test]
fn the_operators_commands_of_a_case_by_their_answers_on_a_real_build() {
    let Some(out) = out("trace") else { return };
    let named = std::env::var("H427_TRACE_FILES").expect("the files to trace");
    let cases = filed(&fixtures_version_2_dir());
    for file in named.split(',') {
        let case = cases.iter().find(|case| case.file == file);
        let case = case.unwrap_or_else(|| panic!("no case file {file}"));
        let trace = out.join(format!("real-trace.{file}.tsv"));
        let mut build = Build::new();
        build.launcher = tracing_launcher(build.scratch.path(), &build.launcher, &trace);
        let began = Instant::now();
        let mut provider = build.provider();
        let report = arrange::run_set(&mut provider, std::slice::from_ref(case));
        provider.stop().expect("the daemon stops");
        let verdict = serde_json::to_string(&report.cases[0].result).expect("a verdict encodes");
        println!("{file}: {verdict} in {}", seconds(began.elapsed()));
    }
}

/// Each file as the run's case number 9 and 99 on a real build of its own, behind that many copies of a case that
/// passes: its verdict beside the one it has as the run's only case. `H427_PHASE=position`.
#[test]
fn a_case_keeps_its_verdict_at_every_place_of_a_run_on_a_real_build() {
    use arrange::{last_verdict, placed};

    let Some(out) = out("position") else { return };
    let workers = number("H427_WORKERS", 12);
    let release = filed(&fixtures_dir());
    let padding = release
        .iter()
        .find(|case| case.file == "bind-accepted.json");
    let padding = padding.expect("the padding's file").clone();
    let mut table = String::from(arrange::PLACES);
    for (dir, cases) in dirs() {
        let places = [0, 9, 99];
        let jobs: Vec<Vec<Filed>> = (places.iter())
            .flat_map(|place| cases.iter().map(|file| placed(&padding, file, *place)))
            .collect();
        let (ran, _) = pooled(&jobs, workers, once);
        let verdicts: Vec<(String, bool)> =
            ran.iter().map(|one| last_verdict(&one.report)).collect();
        let (alone, placed) = verdicts.split_at(cases.len());
        for (place, ran) in places[1..].iter().zip(placed.chunks(cases.len())) {
            let differ = (ran.iter().zip(alone))
                .filter(|((verdict, _), (alone, _))| verdict != alone)
                .count();
            let unpadded = ran.iter().filter(|(_, padded)| !padded).count();
            table += &format!(
                "{dir}\treal build\t{place}\t{}\t{differ}\t{unpadded}\n",
                cases.len()
            );
            std::fs::write(out.join("real-places.tsv"), &table).expect("the table of places");
        }
    }
}
